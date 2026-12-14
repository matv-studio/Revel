//! Réglages de l'outil « Search » (D-237, maquettes `2026-12-14/recherche-1` à `4`) : portée (page,
//! site, liste du CMS), pages ou liste cherchées, boutons de filtres associés, clavier, textes,
//! aperçu dans le canevas, allure (Field, Line, Pill, Window) et couleurs du site, parties.
//!
//! Chaque partie est une fonction à part qui rend une vue effacée (`AnyView`), et les actions passent
//! par [`Cx`] (copiable) : la construction optimisée de l'interface (lto, une unité) reste dans la
//! mémoire des machines de construction.

use crate::Ui;
use crate::editor::Ed;
use leptos::prelude::*;
use revel_edit::Target;
use revel_edit::search as es;
use revel_model::search::{self as m, Look, Pages, Scope, Search};
use revel_model::{Node, PART_ATTR};
use revel_protocol::CmsCollection;
use std::sync::Arc;

/// Commande calculée sur le document du site, pour l'élément visé.
type Make = Box<dyn FnOnce(&revel_model::Site, &Target) -> Option<revel_edit::Command>>;
/// Bouton d'un groupe segmenté : clé du texte, état, action.
type Choice = (&'static str, bool, Box<dyn Fn()>);
/// Action d'un menu (envoyée au menu contextuel commun).
type Action = Arc<dyn Fn() + Send + Sync>;
/// Pastille d'un choix multiple : valeur, libellé, état.
type Chip = (String, String, bool);

/// Interface, document et outil réglé.
#[derive(Clone, Copy)]
struct Cx {
    ui: Ui,
    ed: Ed,
    root: StoredValue<Target>,
}

impl Cx {
    /// Commande calculée sur le document puis appliquée, sélection gardée.
    fn run(self, f: Make) {
        let cmd = self
            .ed
            .doc
            .with_untracked(|d| d.as_ref().and_then(|d| f(d, &self.root.get_value())));
        if let Some(c) = cmd {
            self.ed.apply_keep(self.ui, c);
        }
    }

    /// Réglages lus, changés puis réécrits sur l'élément.
    fn set(self, f: Box<dyn FnOnce(&mut Search)>) {
        self.run(Box::new(move |d, r| es::set(d, r, f).ok()))
    }

    fn texts(self) -> String {
        self.ui.now("insert-text-search", &[])
    }
}

/// Champ de la maquette validée : libellé au-dessus, explication en info-bulle.
fn field(ui: Ui, key: &'static str, control: AnyView) -> AnyView {
    view! {
        <div class="field" data-row=key title=ui.tx(&format!("{key}-help"), &[])>
            <span class="label">{ui.t(key)}</span>
            {control}
        </div>
    }
    .into_any()
}

/// Groupe segmenté sur toute la largeur (un seul choix), icônes facultatives.
fn seg(
    ui: Ui,
    key: &'static str,
    items: Vec<Choice>,
    icons: Option<[fn() -> AnyView; 3]>,
) -> AnyView {
    let buttons = items
        .into_iter()
        .enumerate()
        .map(|(i, (k, on, f))| {
            let icon = icons.and_then(|x| x.get(i).copied()).map(|f| f());
            view! {
                <button type="button" role="radio" class:is-on=on aria-checked=on.to_string()
                    data-value=k title=ui.tx(&format!("{k}-help"), &[])
                    on:click=move |_| { if !on { f() } }>{icon}<span>{ui.t(k)}</span></button>
            }
            .into_any()
        })
        .collect::<Vec<_>>();
    field(
        ui,
        key,
        view! { <div class="segmented" role="radiogroup" aria-label=ui.t(key)>{buttons}</div> }
            .into_any(),
    )
}

/// Choix multiples en pastilles (contenu lu, champs, correspondance).
fn chips(
    ui: Ui,
    key: &'static str,
    items: Vec<Chip>,
    toggle: Arc<dyn Fn(String, bool)>,
) -> AnyView {
    let list = items
        .into_iter()
        .map(|(k, text, on)| {
            let t = toggle.clone();
            let k2 = k.clone();
            view! {
                <button type="button" class="chip chip--choice" class:is-on=on aria-pressed=on.to_string()
                    data-value=k on:click=move |_| t(k2.clone(), !on)>{text}</button>
            }
            .into_any()
        })
        .collect::<Vec<_>>();
    field(
        ui,
        key,
        view! { <div class="chips">{list}</div> }.into_any(),
    )
}

/// Liste déroulante.
fn select(
    ui: Ui,
    key: &'static str,
    options: Vec<(String, String)>,
    current: String,
    set: impl Fn(String) + 'static,
) -> AnyView {
    let options = options
        .into_iter()
        .map(|(v, l)| {
            let on = v == current;
            view! { <option value=v selected=on>{l}</option> }.into_any()
        })
        .collect::<Vec<_>>();
    field(
        ui,
        key,
        view! {
            <div class="select">
                <select class="input" aria-label=ui.t(key) on:change=move |e| set(event_target_value(&e))>{options}</select>
            </div>
        }
        .into_any(),
    )
}

/// Champ de texte validé à la sortie.
fn input_field(ui: Ui, key: &'static str, value: String, f: Arc<dyn Fn(String)>) -> AnyView {
    field(
        ui,
        key,
        view! {
            <input class="input" type="text" prop:value=value aria-label=ui.t(key)
                on:change=move |e| f(event_target_value(&e).trim().to_string())/>
        }
        .into_any(),
    )
}

/// Sous-titre d'une partie des réglages.
fn sub(ui: Ui, key: &'static str) -> AnyView {
    view! { <p class="search-sub">{ui.t(key)}</p> }.into_any()
}

/// Ligne d'un lien réglé (boutons de filtres, filtres de liste) : icône, nom, détail, retrait.
fn linked(
    ui: Ui,
    icon: AnyView,
    name: String,
    detail: String,
    help: String,
    remove: Box<dyn Fn()>,
) -> AnyView {
    view! {
        <div class="search-linked" title=help>
            {icon}<span class="search-linked__name">{name}</span>
            <span class="search-linked__detail">{detail}</span>
            <button type="button" class="search-linked__x" title=ui.t("search-unlink") aria-label=ui.t("search-unlink")
                on:click=move |_| remove()>{crate::icons::close()}</button>
        </div>
    }
    .into_any()
}

/// Bouton « + … » qui ouvre un menu de choix sous lui.
fn add_button(ui: Ui, key: &'static str, items: Vec<(String, Action)>) -> AnyView {
    let empty = items.is_empty();
    let items = StoredValue::new(items);
    view! {
        <button type="button" class="search-add" disabled=empty title=ui.tx(&format!("{key}-help"), &[])
            on:click=move |e: leptos::ev::MouseEvent| {
                use crate::ctxmenu::CtxItem;
                let Some(el) = e.current_target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::Element>(t).ok()) else { return };
                let r = el.get_bounding_client_rect();
                let list = items.with_value(|v| {
                    v.iter()
                        .map(|(l, f)| {
                            let f = f.clone();
                            CtxItem::new(l.clone(), move || f())
                        })
                        .collect::<Vec<_>>()
                });
                crate::ctxmenu::open_at(ui, r.left(), r.bottom() + 4.0, list, false);
            }>{crate::icons::plus()}<span>{ui.t(key)}</span></button>
    }
    .into_any()
}

/// Interrupteur d'une option de `data-revel-search-options`.
fn switch(cx: Cx, s: &Search, key: &'static str, opt: &'static str) -> AnyView {
    crate::toolparts::switch_row(cx.ui, key, s.has(opt), move |v| {
        cx.set(Box::new(move |s| {
            s.options.retain(|o| o != opt);
            if v {
                s.options.push(opt.to_string());
            }
        }))
    })
}

/// Réglages, si l'élément est une recherche.
pub fn settings(ui: Ui, ed: Ed, at: &Target, node: &Node) -> Option<AnyView> {
    let s = Search::read(&|k| node.attr(k).map(|v| v.unwrap_or("").to_string()))?;
    let cx = Cx {
        ui,
        ed,
        root: StoredValue::new(at.clone()),
    };
    let scope = s.scope;
    let scope_row = seg(
        ui,
        "search-in",
        [
            ("search-in-page", Scope::Page),
            ("search-in-site", Scope::Site),
            ("search-in-list", Scope::List),
        ]
        .into_iter()
        .map(|(k, sc)| {
            let f: Box<dyn Fn()> = Box::new(move || {
                let t = cx.texts();
                cx.run(Box::new(move |d, r| es::set_scope(d, r, sc, &t).ok()))
            });
            (k, scope == sc, f)
        })
        .collect(),
        Some([crate::icons::page, crate::icons::globe, crate::icons::list]),
    );
    // Collections lues à part (chargées après l'ouverture) : lignes refaites quand elles arrivent.
    let cols = crate::blocks::collections(ed);
    let by_scope = {
        let (s, at) = (s.clone(), at.clone());
        view! {
            {move || {
                cols.track();
                match scope {
                    Scope::Site => site_rows(cx, &s, cols),
                    Scope::List => list_rows(cx, &s, &at, cols),
                    Scope::Page => page_rows(cx, &s),
                }
            }}
        }
        .into_any()
    };
    let common = common_rows(cx, &s, at, node);
    let look = look_group(cx, &s, node);
    Some(
        view! {
            <div class="insp-group search-settings" data-role="search">
                <p class="panel-title tool-head" title=ui.t("search-tool-help")>{crate::icons::search()}<span>{ui.t("search-tool")}</span></p>
                {scope_row}
                {by_scope}
                {common}
            </div>
            {look}
        }
        .into_any(),
    )
}

/// Champs des collections cherchées qu'on peut changer en boutons (textes et choix), avec le
/// nombre de boutons qu'ils donnent (valeurs distinctes des contenus).
fn filter_fields(cols: &[CmsCollection], pages: &Pages) -> Vec<(String, String, usize)> {
    let wanted: Vec<&CmsCollection> = match pages {
        Pages::Collections(c) => cols.iter().filter(|x| c.contains(&x.id)).collect(),
        _ => cols.iter().filter(|x| !x.id.contains('+')).collect(),
    };
    let mut out: Vec<(String, String, usize)> = Vec::new();
    for c in &wanted {
        for f in &c.fields {
            if f.hidden
                || !matches!(f.kind.as_deref(), Some("select") | Some("string") | None)
                || out.iter().any(|(n, _, _)| *n == f.name)
            {
                continue;
            }
            let mut values: Vec<String> = Vec::new();
            for c in &wanted {
                for (v, _) in crate::widgets::field_buttons(c, &f.name) {
                    if !values.contains(&v) {
                        values.push(v);
                    }
                }
            }
            // Champ dont chaque contenu a sa propre valeur (titre, adresse, texte libre) : pas des
            // boutons, sauf un champ à choix.
            let total: usize = wanted.iter().map(|c| c.entries.len()).sum();
            if values.is_empty() || (values.len() >= total && f.kind.as_deref() != Some("select")) {
                continue;
            }
            out.push((
                f.name.clone(),
                f.label.clone().unwrap_or_else(|| f.name.clone()),
                values.len(),
            ));
        }
    }
    out
}

/// Portée Site : pages cherchées (la liste déroulante choisit ce qui peut s'afficher), contenu lu,
/// nombre de résultats, sections, extrait, boutons de filtres.
fn site_rows(cx: Cx, s: &Search, cols: RwSignal<Vec<CmsCollection>>) -> AnyView {
    let ui = cx.ui;
    let cur = match &s.pages {
        Pages::All => String::new(),
        Pages::Collections(c) => format!("col:{}", c.join(",")),
        Pages::Path(_) => "path".into(),
    };
    let options = cols.with_untracked(|cs| {
        let mut o = vec![(String::new(), ui.now("search-pages-all", &[]))];
        o.extend(cs.iter().filter(|c| !c.id.contains('+')).map(|c| {
            (
                format!("col:{}", c.id),
                ui.now(
                    "search-pages-collection",
                    &[("name", crate::blocks::label_of(c))],
                ),
            )
        }));
        o.push(("path".into(), ui.now("search-pages-path", &[])));
        o
    });
    let pages_row = select(ui, "search-pages", options, cur, move |v| {
        cx.set(Box::new(move |s| {
            s.pages = if let Some(c) = v.strip_prefix("col:") {
                Pages::Collections(c.split(',').map(str::to_string).collect())
            } else if v == "path" {
                Pages::Path("/".into())
            } else {
                Pages::All
            }
        }))
    });
    let path_row = match &s.pages {
        Pages::Path(p) => Some(input_field(
            ui,
            "search-path",
            p.clone(),
            Arc::new(move |v: String| {
                let v = if v.starts_with('/') {
                    v
                } else {
                    format!("/{v}")
                };
                cx.set(Box::new(move |s| s.pages = Pages::Path(v)))
            }),
        )),
        _ => None,
    };
    let content = m::CONTENT_KEYS
        .iter()
        .map(|k| {
            (
                k.to_string(),
                ui.now(&format!("search-content-{k}"), &[]),
                s.content.iter().any(|c| c == k),
            )
        })
        .collect();
    let content_row = chips(
        ui,
        "search-content",
        content,
        Arc::new(move |k: String, on: bool| {
            cx.set(Box::new(move |s| {
                s.content.retain(|c| *c != k);
                if on {
                    s.content.push(k);
                }
                if s.content.is_empty() {
                    s.content.push("title".into());
                }
            }))
        }),
    );
    let numbers = numbers(cx, s.max, s.min);
    // Boutons de filtres : un champ des pages cherchées, ajouté par « + » ou retiré par la croix.
    let fields = cols.with_untracked(|cs| filter_fields(cs, &s.pages));
    let set_filters = move |v: Option<String>| {
        let all = ui.now("filters-all", &[]);
        cx.run(Box::new(move |d, r| {
            es::site_filters(d, r, v.as_deref(), &all).ok()
        }))
    };
    let filters = match &s.filter_field {
        Some(f) => {
            let (label, n) = fields
                .iter()
                .find(|(name, _, _)| name == f)
                .map(|(_, l, n)| (l.clone(), *n))
                .unwrap_or_else(|| (f.clone(), 0));
            let detail = if n > 0 {
                ui.now("search-filter-buttons-n", &[("n", n.to_string())])
            } else {
                ui.now("search-filter-buttons", &[])
            };
            linked(
                ui,
                crate::icons::filter(),
                label.clone(),
                detail,
                ui.now("search-filter-field-help", &[]),
                Box::new(move || set_filters(None)),
            )
        }
        None => add_button(
            ui,
            "search-filter-add",
            fields
                .into_iter()
                .map(|(name, label, _)| {
                    let f: Action = Arc::new(move || set_filters(Some(name.clone())));
                    (label, f)
                })
                .collect(),
        ),
    };
    let counts = s
        .filters
        .is_some()
        .then(|| switch(cx, s, "search-counts", "counts"));
    view! {
        {pages_row}
        {path_row}
        {content_row}
        {numbers}
        {switch(cx, s, "search-sections", "sections")}
        {switch(cx, s, "search-excerpt", "excerpt")}
        {switch(cx, s, "search-group", "group")}
        {sub(ui, "search-filters")}
        {filters}
        {counts}
    }
    .into_any()
}

/// Nombre de résultats montrés et lettres tapées avant les premiers.
fn numbers(cx: Cx, max: u32, min: u32) -> AnyView {
    let ui = cx.ui;
    let options = (1..=4u32)
        .map(|n| {
            view! {
                <option value=n.to_string() selected=n == min>{ui.now("search-min-n", &[("n", n.to_string())])}</option>
            }
            .into_any()
        })
        .collect::<Vec<_>>();
    view! {
        <div class="field-pair search-numbers">
            <label class="field" data-row="search-max" title=ui.t("search-max-help")>
                <span class="label">{ui.t("search-max")}</span>
                <input class="input" type="number" min="1" max="50" step="1" prop:value=max.to_string()
                    on:change=move |e| {
                        if let Ok(n) = event_target_value(&e).trim().parse::<u32>() {
                            cx.set(Box::new(move |s| s.max = n.clamp(1, 50)))
                        }
                    }/>
            </label>
            <label class="field" data-row="search-min" title=ui.t("search-min-help")>
                <span class="label">{ui.t("search-min")}</span>
                <div class="select">
                    <select class="input" on:change=move |e| {
                        if let Ok(n) = event_target_value(&e).parse::<u32>() {
                            cx.set(Box::new(move |s| s.min = n))
                        }
                    }>{options}</select>
                </div>
            </label>
        </div>
    }
    .into_any()
}

/// Liste du CMS reliée (celle dont le conteneur porte le nom de l'outil).
fn bound_list(
    cx: Cx,
    s: &Search,
    at: &Target,
    lists: &[revel_edit::listfilters::ListOnPage],
) -> Option<String> {
    cx.ed.doc.with_untracked(|d| {
        let d = d.as_ref()?;
        let name = s.list.clone()?;
        lists
            .iter()
            .find(|l| {
                let each = Target {
                    owner: at.owner.clone(),
                    node: l.each.clone(),
                };
                revel_edit::address::locate(d, &each)
                    .ok()
                    .and_then(|(p, _)| p.node)
                    .and_then(|p| {
                        revel_edit::address::node(
                            d,
                            &Target {
                                owner: at.owner.clone(),
                                node: p,
                            },
                        )
                        .ok()
                        .cloned()
                    })
                    .is_some_and(|n| n.attr(m::SCOPE).flatten() == Some(name.as_str()))
            })
            .map(|l| l.each.clone())
    })
}

/// Portée Liste : liste de la page, champs lus, surlignage, filtres de liste combinés.
fn list_rows(cx: Cx, s: &Search, at: &Target, cols: RwSignal<Vec<CmsCollection>>) -> AnyView {
    let ui = cx.ui;
    let lists = cx.ed.doc.with_untracked(|d| {
        d.as_ref()
            .map(|d| revel_edit::listfilters::lists(d, &at.owner))
            .unwrap_or_default()
    });
    let bound = bound_list(cx, s, at, &lists);
    let mut lopts = vec![(String::new(), ui.now("search-list-pick", &[]))];
    cols.with_untracked(|cs| {
        for l in &lists {
            let name = cs
                .iter()
                .find(|c| c.id == l.collection)
                .map(crate::blocks::label_of)
                .unwrap_or_else(|| l.collection.clone());
            lopts.push((
                l.each.clone(),
                ui.now("filters-list-name", &[("name", name)]),
            ));
        }
    });
    let fields0 = s.fields.clone();
    let list_row = select(
        ui,
        "search-list",
        lopts,
        bound.clone().unwrap_or_default(),
        move |v| {
            if v.is_empty() {
                return;
            }
            let f = fields0.clone();
            cx.run(Box::new(move |d, r| es::bind_list(d, r, &v, &f).ok()))
        },
    );
    let fields_row = bound.and_then(|each| {
        let c = lists.iter().find(|l| l.each == each)?.collection.clone();
        let mut items: Vec<Chip> = cols.with_untracked(|cs| {
            cs.iter()
                .find(|x| x.id == c)
                .map(|x| {
                    x.fields
                        .iter()
                        .filter(|f| {
                            !f.hidden
                                && !matches!(
                                    f.kind.as_deref(),
                                    Some("image" | "file" | "boolean" | "number" | "date")
                                )
                        })
                        .map(|f| {
                            (
                                f.name.clone(),
                                f.label.clone().unwrap_or_else(|| f.name.clone()),
                                s.fields.contains(&f.name),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default()
        });
        items.push((
            "content".into(),
            ui.now("search-fields-content", &[]),
            s.fields.iter().any(|f| f == "content"),
        ));
        let current = s.fields.clone();
        Some(chips(
            ui,
            "search-fields",
            items,
            Arc::new(move |k: String, on: bool| {
                let mut f = current.clone();
                f.retain(|x| *x != k);
                if on {
                    f.push(k);
                }
                if f.is_empty() {
                    return;
                }
                let each = each.clone();
                cx.run(Box::new(move |d, r| es::bind_list(d, r, &each, &f).ok()))
            }),
        ))
    });
    // Filtres de liste de la page : reliés (ligne avec croix) ou à relier (« + »).
    let groups = cx.ed.doc.with_untracked(|d| {
        d.as_ref()
            .map(|d| es::filter_groups(d, at))
            .unwrap_or_default()
    });
    let link = move |v: Option<String>| {
        cx.run(Box::new(move |d, r| {
            es::link_filters(d, r, v.as_deref()).ok()
        }))
    };
    let filters = match &s.filters {
        Some(g) => linked(
            ui,
            crate::icons::link(),
            ui.now("search-filter-group", &[]),
            format!("· {g}"),
            ui.now("search-filter-group-help", &[]),
            Box::new(move || link(None)),
        ),
        None => add_button(
            ui,
            "search-filter-link",
            groups
                .into_iter()
                .map(|g| {
                    let label = ui.now("search-filter-group-name", &[("name", g.clone())]);
                    let f: Action = Arc::new(move || link(Some(g.clone())));
                    (label, f)
                })
                .collect(),
        ),
    };
    let or = s.or;
    let linked_now = s.filters.is_some();
    let combine = linked_now.then(|| {
        seg(
            ui,
            "search-combine",
            vec![
                (
                    "search-combine-and",
                    !or,
                    Box::new(move || cx.set(Box::new(|s| s.or = false))) as Box<dyn Fn()>,
                ),
                (
                    "search-combine-or",
                    or,
                    Box::new(move || cx.set(Box::new(|s| s.or = true))),
                ),
            ],
            None,
        )
    });
    let counts = linked_now.then(|| switch(cx, s, "search-counts", "counts"));
    view! {
        {list_row}
        {fields_row}
        {switch(cx, s, "search-highlight", "highlight")}
        {sub(ui, "search-filters")}
        {filters}
        {combine}
        {counts}
    }
    .into_any()
}

/// Portée Page : zone cherchée, correspondance, compteur, parties fermées ouvertes.
fn page_rows(cx: Cx, s: &Search) -> AnyView {
    let ui = cx.ui;
    let area = s.area.clone();
    let mut aopts = vec![
        ("main".to_string(), ui.now("search-area-main", &[])),
        ("body".to_string(), ui.now("search-area-body", &[])),
    ];
    if area.starts_with('#') {
        aopts.push((area.clone(), area.clone()));
    }
    let area_row = select(ui, "search-area", aopts, area, move |v| {
        cx.set(Box::new(move |s| s.area = v))
    });
    let match_row = chips(
        ui,
        "search-match",
        vec![
            ("case".into(), ui.now("search-match-case", &[]), s.case),
            ("words".into(), ui.now("search-match-words", &[]), s.words),
            (
                "accents".into(),
                ui.now("search-match-accents", &[]),
                !s.accents,
            ),
        ],
        Arc::new(move |k: String, on: bool| {
            cx.set(Box::new(move |s| match k.as_str() {
                "case" => s.case = on,
                "words" => s.words = on,
                _ => s.accents = !on,
            }))
        }),
    );
    view! {
        {area_row}
        {match_row}
        {switch(cx, s, "search-counter", "counter")}
        {switch(cx, s, "search-open-hidden", "open")}
    }
    .into_any()
}

/// Partie marquée `data-revel-part` sous l'outil.
fn find_part<'a>(n: &'a Node, p: &str) -> Option<&'a Node> {
    if n.attr(PART_ATTR).flatten() == Some(p) {
        return Some(n);
    }
    match n {
        Node::Element { children, .. } => children.iter().find_map(|c| find_part(c, p)),
        _ => None,
    }
}

/// Clavier, adresse, textes et aperçu dans le canevas.
fn common_rows(cx: Cx, s: &Search, at: &Target, node: &Node) -> AnyView {
    let ui = cx.ui;
    let key = s.key.clone();
    let key_row = seg(
        ui,
        "search-key",
        [
            ("search-key-none", ""),
            ("search-key-slash", "/"),
            ("search-key-k", "k"),
        ]
        .into_iter()
        .map(|(k, v)| {
            let f: Box<dyn Fn()> =
                Box::new(move || cx.set(Box::new(move |s| s.key = v.to_string())));
            (k, key == v, f)
        })
        .collect(),
        None,
    );
    let param_row = (s.scope != Scope::Page).then(|| {
        crate::toolparts::switch_row(ui, "search-param", s.param.is_some(), move |on| {
            cx.set(Box::new(move |s| s.param = on.then(|| "q".to_string())))
        })
    });
    // Invite (attribut de la saisie) et « aucun résultat » (texte de sa partie, traduit dans
    // Localisation) côte à côte.
    let input = find_part(node, m::part::INPUT);
    let input_id = input.and_then(|i| revel_model::ids::node_id(i).map(str::to_string));
    let placeholder = input
        .and_then(|i| i.attr("placeholder").flatten().map(str::to_string))
        .unwrap_or_default();
    let empty_id = find_part(node, m::part::EMPTY)
        .and_then(|e| revel_model::ids::node_id(e).map(str::to_string));
    let owner = StoredValue::new(at.owner.clone());
    let placeholder_field = input_id.map(|id| {
        input_field(
            ui,
            "search-placeholder",
            placeholder,
            Arc::new(move |v: String| {
                let at = Target {
                    owner: owner.get_value(),
                    node: id.clone(),
                };
                cx.ed.apply_keep(
                    ui,
                    revel_edit::Command::Batch {
                        commands: vec![
                            revel_edit::Command::SetAttr {
                                at: at.clone(),
                                name: "placeholder".into(),
                                value: Some(v.clone()),
                            },
                            revel_edit::Command::SetAttr {
                                at,
                                name: "aria-label".into(),
                                value: Some(v),
                            },
                        ],
                    },
                )
            }),
        )
    });
    let empty_field = empty_id.map(|id| {
        let id = StoredValue::new(id);
        let value = move || {
            cx.ed.doc.with(|d| {
                d.as_ref()
                    .and_then(|d| crate::toolparts::text_of(d, &owner.get_value(), &id.get_value()))
                    .map(|(_, t)| t)
                    .unwrap_or_default()
            })
        };
        field(
            ui,
            "search-empty",
            view! {
                <input class="input" type="text" prop:value=value aria-label=ui.t("search-empty")
                    on:change=move |e| crate::toolparts::rename(ui, cx.ed, &owner.get_value(), &id.get_value(), event_target_value(&e))/>
            }
            .into_any(),
        )
    });
    // Aperçu : mots cherchés dans le canevas, dans la langue montrée.
    let lang = move || {
        cx.ed
            .locale
            .get()
            .or_else(|| {
                cx.ed
                    .doc
                    .with(|d| d.as_ref().map(|d| d.default_locale.clone()))
            })
            .unwrap_or_default()
            .to_uppercase()
    };
    let preview = s.preview.clone().unwrap_or_default();
    let preview_field = field(
        ui,
        "search-preview",
        view! {
            <span class="search-preview">
                <input class="input" type="text" prop:value=preview aria-label=ui.t("search-preview")
                    on:change=move |e| {
                        let v = event_target_value(&e).trim().to_string();
                        cx.set(Box::new(move |s| s.preview = (!v.is_empty()).then_some(v)))
                    }/>
                <span class="search-lang" title=ui.t("search-preview-lang")>{lang}</span>
            </span>
        }
        .into_any(),
    );
    let sub_key = if s.scope == Scope::Page {
        "search-keyboard-only"
    } else {
        "search-keyboard"
    };
    view! {
        {sub(ui, sub_key)}
        {key_row}
        {param_row}
        <div class="field-pair">{placeholder_field}{empty_field}</div>
        {preview_field}
    }
    .into_any()
}

/// Couleur du surlignage ou du résultat actif (couleurs du site gardées en `var(--x)`).
fn color_field(
    cx: Cx,
    key: &'static str,
    value: Option<String>,
    f: fn(&mut Search, Option<String>),
) -> AnyView {
    let ui = cx.ui;
    let sx = crate::styles::Sx::new(ui, cx.ed);
    let v = value.clone().unwrap_or_default();
    let v2 = v.clone();
    field(
        ui,
        key,
        view! {
            <crate::styles::ColorInput sx
                value=Signal::derive(move || value.clone())
                hint=Signal::derive(move || v.clone())
                resolved=Signal::derive(move || crate::styles::site_color_css(sx, &v2))
                on_preview=Callback::new(|_: String| {})
                on_commit=Callback::new(move |c: Option<String>| {
                    let css = match c {
                        None => None,
                        Some(c) if revel_style::values::is_var(&c) => Some(c),
                        Some(c) => revel_style::values::Rgba::parse(&c).map(|x| {
                            if x.alpha() >= 1.0 {
                                x.hex6()
                            } else {
                                format!("{}{:02x}", x.hex6(), (x.a * 255.0).round() as u8)
                            }
                        }),
                    };
                    cx.set(Box::new(move |s| f(s, css)))
                })
                label=key/>
        }
        .into_any(),
    )
}

/// Allure (vignettes), couleurs et parties (un clic choisit le calque).
fn look_group(cx: Cx, s: &Search, node: &Node) -> AnyView {
    let ui = cx.ui;
    let look = s.look;
    let tiles = Look::ALL
        .into_iter()
        .map(|l| {
            let on = l == look;
            let k = format!("search-look-{}", l.as_str());
            view! {
                <button type="button" role="radio" class="skin-tile" class:is-on=on aria-checked=on.to_string()
                    data-look=l.as_str() title=ui.tx(&format!("{k}-help"), &[])
                    on:click=move |_| {
                        if !on {
                            let t = cx.texts();
                            cx.run(Box::new(move |d, r| es::set_look(d, r, l, &t).ok()))
                        }
                    }>
                    <span class="search-thumb" data-look=l.as_str() aria-hidden="true"><b></b><u></u><s></s></span>
                    <span class="skin-tile__name">{ui.tx(&k, &[])}</span>
                </button>
            }
            .into_any()
        })
        .collect::<Vec<_>>();
    fn collect(n: &Node, out: &mut Vec<(String, String)>) {
        if let Some(p) = n.attr(PART_ATTR).flatten()
            && matches!(
                p,
                "open" | "field" | "results" | "result" | "section" | "group" | "filter" | "empty"
            )
            && let Some(id) = revel_model::ids::node_id(n)
            && !out.iter().any(|(k, _)| k == p)
        {
            out.push((p.to_string(), id.to_string()));
        }
        if let Node::Element { children, .. } | Node::Each { children, .. } = n {
            for c in children {
                collect(c, out);
            }
        }
    }
    let mut parts = Vec::new();
    collect(node, &mut parts);
    let part_chips = parts
        .into_iter()
        .map(|(p, id)| {
            view! {
                <button type="button" class="search-part" data-part=p.clone()
                    on:click=move |_| { ui.goto_node.set(Some(id.clone())); crate::editor::take_goto_node(ui, cx.ed); }>
                    {ui.tx(&format!("search-part-{p}"), &[])}
                </button>
            }
            .into_any()
        })
        .collect::<Vec<_>>();
    view! {
        <div class="insp-group search-look" data-role="search-look">
            <p class="panel-title tool-head">{ui.t("search-look")}</p>
            <div class="skin-tiles skin-tiles--4" role="radiogroup" aria-label=ui.t("search-look")>{tiles}</div>
            <div class="field-pair">
                {color_field(cx, "search-mark", s.mark.clone(), |s, v| s.mark = v)}
                {color_field(cx, "search-active", s.active.clone(), |s, v| s.active = v)}
            </div>
            {field(ui, "search-parts", view! { <div class="search-parts">{part_chips}</div> }.into_any())}
        </div>
    }
    .into_any()
}
