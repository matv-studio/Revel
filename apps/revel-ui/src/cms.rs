//! Vue CMS (étapes 2.12, 3.1, 3.3) : collections de contenus en tableau (recherche, tri) et fiche
//! du contenu choisi, modifiable champ par champ ; création et suppression de contenus. Le schéma
//! de Pages CMS (`.pages.yml`) donne les libellés, les colonnes, le tri et les contrôles
//! (`cmsfields`). Chaque modification est une commande (`SetEntryField`, `SetEntryBody`,
//! `CreateEntry`, `WriteEntry`) appliquée par le cœur, annulable (Ctrl+Z) ; le fichier Markdown
//! reste lisible par Pages CMS.

use crate::cmsfields::{self, Cols, label_of};
use crate::cmsschema::{FieldSettings, NewField, SchemaList};
use crate::dialog::Ask;
use crate::site::capitalize;
use crate::{Route, Tab, Ui, api, icons};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use revel_edit::{Command, EditState};
use revel_protocol::{CmsCollection, CmsEntry, CmsField, SiteSummary};
use serde_json::Value;
use std::collections::HashMap;

/// Variables techniques des en-têtes, gardées hors du tableau (visibles dans la fiche).
const HIDDEN: &[&str] = &[
    "layout",
    "permalink",
    "eleventyExcludeFromCollections",
    "eleventyComputed",
    "eleventyNavigation",
];
/// Noms habituels du champ titre.
const TITLES: &[&str] = &["title", "titre", "name", "nom"];
/// Colonnes affichées en plus du titre (sans colonnes déclarées par le schéma).
const MAX_COLUMNS: usize = 5;

/// Fusion d'un en-tête traduit sur celui de la langue principale (objets clé par clé).
pub(crate) fn merge_json(base: &mut Value, over: &Value) {
    match (base, over) {
        (Value::Object(b), Value::Object(o)) => {
            for (k, v) in o {
                match b.get_mut(k) {
                    Some(x) => merge_json(x, v),
                    None => {
                        b.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (b, o) => *b = o.clone(),
    }
}

/// Collection vue dans une autre langue (3.8) : dossier de la langue (les modifications y sont
/// écrites, le contenu copié au besoin par le cœur), contenus traduits ou, à défaut, ceux de la
/// langue principale ; noms des fichiers traduits.
pub(crate) fn localized(c: &CmsCollection, code: &str) -> Option<(CmsCollection, Vec<String>)> {
    let own = c.locales.get(code)?;
    let mut l = c.clone();
    l.folder = revel_model::locale_folder(&c.folder, code);
    l.locales.clear();
    let mut done = Vec::new();
    for e in &mut l.entries {
        e.url = e.url.as_ref().map(|u| format!("/{code}{u}"));
        if let Some(t) = own.iter().find(|t| t.file == e.file) {
            merge_json(&mut e.data, &t.data);
            if !t.body.trim().is_empty() {
                e.body = t.body.clone();
            }
            done.push(e.file.clone());
        }
    }
    Some((l, done))
}

/// Nom affiché d'une collection.
pub(crate) fn col_label(c: &CmsCollection) -> String {
    c.label.clone().unwrap_or_else(|| capitalize(&c.id))
}

/// Champ principal (titre) : celui du schéma, sinon un nom habituel, sinon (schéma) le premier
/// champ simple.
pub(crate) fn primary_of(c: &CmsCollection) -> Option<String> {
    if let Some(p) = c.view.as_ref().and_then(|v| v.primary.clone()) {
        return Some(p);
    }
    c.fields
        .iter()
        .find(|f| TITLES.contains(&f.name.to_lowercase().as_str()))
        .or_else(|| {
            c.schema.as_ref().and(
                c.fields
                    .iter()
                    .find(|f| !f.hidden && !matches!(f.kind.as_deref(), Some("object" | "block"))),
            )
        })
        .map(|f| f.name.clone())
}

/// Colonnes du tableau : celles du schéma (`view.fields`), sinon les premiers champs simples.
pub(crate) fn columns_of(c: &CmsCollection, primary: Option<&String>) -> Vec<CmsField> {
    if let Some(v) = c.view.as_ref().filter(|v| !v.fields.is_empty()) {
        return v
            .fields
            .iter()
            .filter(|n| Some(*n) != primary)
            .map(|n| {
                c.fields
                    .iter()
                    .find(|f| &f.name == n)
                    .cloned()
                    .unwrap_or_else(|| CmsField {
                        name: n.clone(),
                        ..Default::default()
                    })
            })
            .collect();
    }
    c.fields
        .iter()
        .filter(|f| {
            Some(&f.name) != primary
                && !f.hidden
                && !HIDDEN.contains(&f.name.as_str())
                && !matches!(
                    f.kind.as_deref(),
                    Some("object" | "block" | "rich_text" | "code")
                )
        })
        .take(MAX_COLUMNS)
        .cloned()
        .collect()
}

/// Libellés des valeurs d'une colonne de choix ou de références.
fn value_labels(cols: &[CmsCollection], f: &CmsField) -> Option<HashMap<String, String>> {
    match f.kind.as_deref() {
        Some("select") => Some(cmsfields::choices(f).into_iter().collect()),
        Some("reference") => Some(cmsfields::reference_choices(cols, f).into_iter().collect()),
        _ => None,
    }
}

/// Image à montrer en vignette dans une cellule : champ image (ou valeur qui est une image),
/// première image d'une liste.
fn image_of(f: &CmsField, v: Option<&Value>) -> Option<String> {
    let first = match v? {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().find_map(|x| x.as_str())?.to_string(),
        _ => return None,
    };
    let typed = matches!(f.kind.as_deref(), Some("image"));
    (!first.trim().is_empty() && (typed || cmsfields::is_image(&first))).then_some(first)
}

/// Valeur d'un champ en texte court (cellule du tableau).
fn cell(
    ui: Ui,
    f: &CmsField,
    v: Option<&Value>,
    labels: Option<&HashMap<String, String>>,
) -> String {
    let name = |s: &str| {
        labels
            .and_then(|l| l.get(s))
            .cloned()
            .unwrap_or_else(|| s.to_string())
    };
    // Marqueur de publication : état écrit (« Published » / « Archived », D-203).
    if matches!(f.name.as_str(), "published" | "draft")
        && matches!(v, None | Some(Value::Null) | Some(Value::Bool(_)))
    {
        let archived = v.and_then(Value::as_bool) == Some(f.name == "draft");
        return ui.now(
            if archived {
                "cms-archived"
            } else {
                "cms-published"
            },
            &[],
        );
    }
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::Bool(b)) => if *b { "✓" } else { "—" }.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => {
            // Date : date locale (et heure si le champ en a une).
            if cmsfields::is_date(s) || f.kind.as_deref() == Some("date") {
                let iso = if f.kind.as_deref() == Some("date") {
                    cmsfields::date_read(f, s)
                } else {
                    s.clone()
                };
                let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&iso));
                if !iso.is_empty() && !d.get_time().is_nan() {
                    let opts = js_sys::Object::new();
                    let _ = js_sys::Reflect::set(&opts, &"dateStyle".into(), &"medium".into());
                    if iso.len() > 10 {
                        let _ = js_sys::Reflect::set(&opts, &"timeStyle".into(), &"short".into());
                    }
                    return d
                        .to_locale_string(&ui.lang(), &opts)
                        .as_string()
                        .unwrap_or_else(|| s.clone());
                }
            }
            name(s)
        }
        Some(Value::Array(a)) => {
            if a.iter().all(|x| x.is_string()) && (a.len() <= 3 || labels.is_some()) {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .map(name)
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                ui.tx("cms-items", &[("count", a.len().to_string())])
            }
        }
        Some(Value::Object(m)) => ui.tx("cms-fields", &[("count", m.len().to_string())]),
    }
}

/// Titre d'une entrée : champ titre, sinon nom du fichier.
fn entry_title(e: &CmsEntry, title: &Option<String>) -> String {
    title
        .as_ref()
        .and_then(|t| e.data.get(t))
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| e.file.clone())
}

/// Archiver (`published: false`, lu aussi par Eleventy dans les sites existants) ou désarchiver
/// (marqueurs `published` et `draft` retirés) un contenu, en une étape d'annulation (D-202).
fn archive_command(folder: String, e: &CmsEntry, archive: bool) -> Command {
    let set = |key: &str, value: Option<Value>| Command::SetEntryField {
        folder: folder.clone(),
        file: e.file.clone(),
        key: key.into(),
        value,
    };
    if archive {
        return set("published", Some(Value::Bool(false)));
    }
    let commands = ["published", "draft"]
        .into_iter()
        .filter(|k| e.data.get(*k).is_some())
        .map(|k| set(k, None))
        .collect();
    Command::Batch { commands }
}

/// Contenu archivé, donc absent du site publié (`published: false`, ou `draft: true` des
/// contenus importés).
fn is_draft(e: &CmsEntry) -> bool {
    e.data.get("draft").and_then(Value::as_bool) == Some(true)
        || e.data.get("published").and_then(Value::as_bool) == Some(false)
}

/// Nouveau contenu : nom de fichier (modèle de la collection, sinon tiré du titre, unique) et
/// en-tête dans l'ordre du schéma : titre, adresse (`slug`) tirée du titre, valeurs par défaut,
/// date du jour pour les dates (comme Pages CMS).
fn new_entry_data(c: &CmsCollection, primary: &str, title: &str) -> (String, Value) {
    let taken = |s: &str| {
        c.entries
            .iter()
            .any(|e| e.file == s || e.data.get("slug").and_then(Value::as_str) == Some(s))
    };
    let unique = |base: String| {
        let mut s = base.clone();
        let mut n = 2;
        while taken(&s) {
            s = format!("{base}-{n}");
            n += 1;
        }
        s
    };
    let slug = unique(cmsfields::slugify(title));
    let mut data = serde_json::Map::new();
    if c.schema.is_none() {
        data.insert(primary.into(), Value::String(title.into()));
        if c.fields.iter().any(|f| f.name == "date") {
            let iso = js_sys::Date::new_0()
                .to_iso_string()
                .as_string()
                .unwrap_or_default();
            data.insert("date".into(), Value::String(iso.chars().take(10).collect()));
        }
        return (slug, Value::Object(data));
    }
    for f in c.fields.iter().filter(|f| !f.hidden) {
        let v = if f.name == primary {
            Some(Value::String(title.into()))
        } else if let Some(d) = &f.default {
            Some(d.clone())
        } else if f.name == "slug" && matches!(f.kind.as_deref(), None | Some("string")) {
            Some(Value::String(slug.clone()))
        } else if f.kind.as_deref() == Some("date") && !f.list {
            Some(Value::String(cmsfields::date_now(f)))
        } else {
            None
        };
        if let Some(v) = v {
            data.insert(f.name.clone(), v);
        }
    }
    if !data.contains_key(primary) {
        data.insert(primary.into(), Value::String(title.into()));
    }
    let data = Value::Object(data);
    let file = c
        .filename
        .as_deref()
        .and_then(|t| cmsfields::file_from_template(t, primary, &data))
        .map(|f| if f == slug { f } else { unique(f) })
        .unwrap_or(slug);
    (file, data)
}

/// Largeur du volet de la fiche : par défaut, minimale, maximale (px).
const ITEM_W: f64 = 420.0;
const ITEM_MIN: f64 = 320.0;
const ITEM_MAX: f64 = 1100.0;

/// Position de la vue CMS, gardée d'un onglet à l'autre (D-172) : collection, fiche ouverte,
/// mode Champs, recherche, tri, défilement du tableau.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CmsPos {
    site: String,
    current: Option<String>,
    /// Nom de la collection (bouton de retour de l'éditeur).
    pub label: Option<String>,
    open: Option<String>,
    fields: bool,
    field: Option<String>,
    query: String,
    sort: Option<Option<(String, bool)>>,
    scroll: (i32, i32),
}

#[component]
pub fn CmsView(site: SiteSummary) -> impl IntoView {
    let ui = expect_context::<Ui>();
    // Position laissée en quittant l'onglet, pour ce site.
    let saved = ui
        .cms_pos
        .get_untracked()
        .filter(|p| p.site == site.path)
        .unwrap_or_default();
    let cols = RwSignal::new(None::<Vec<CmsCollection>>);
    let current = RwSignal::new(saved.current.clone());
    let open = RwSignal::new(saved.open.clone());
    // Mode « Champs » (schéma de la collection) et champ choisi.
    let fields_mode = RwSignal::new(saved.fields);
    let sel_field = RwSignal::new(saved.field.clone());
    let query = RwSignal::new(saved.query.clone());
    // Tri choisi ; `None` : celui du schéma (`view.sort`).
    let sort = RwSignal::new(saved.sort.clone());
    let table = NodeRef::<leptos::html::Div>::new();
    let state = RwSignal::new(None::<EditState>);
    // Traductions automatiques à relire (D-36), par langue : clés `entry:<dossier>/<fichier>`.
    let marks = RwSignal::new(std::collections::BTreeMap::<
        String,
        std::collections::BTreeSet<String>,
    >::new());
    let path = StoredValue::new(site.path.clone());
    let site_locale = StoredValue::new(site.locale.clone());
    // Identifiants de toutes les collections du site (y compris sans dossier).
    let site_ids = StoredValue::new(
        site.collections
            .iter()
            .map(|c| c.id.clone())
            .collect::<Vec<_>>(),
    );
    let feed_state = crate::feeds::FeedState::new();
    // Après une reprise ou un réglage des flux : contenus et historique relus.
    let feed_done = RwSignal::new(0u32);
    let reload = move || {
        let Some(p) = path.try_get_value() else {
            return;
        };
        spawn_local(async move {
            let r = api::cms_collections(&p).await;
            // Vue fermée pendant la lecture.
            if current.is_disposed() {
                return;
            }
            match r {
                Ok(c) => {
                    if !current
                        .get_untracked()
                        .is_some_and(|id| c.iter().any(|c| c.id == id))
                    {
                        current.set(c.first().map(|c| c.id.clone()));
                        open.set(None);
                    }
                    let localized = c.iter().any(|c| !c.locales.is_empty());
                    cols.set(Some(c));
                    if localized
                        && let Ok(o) = api::edit_open(&p).await
                        && !marks.is_disposed()
                    {
                        marks.set(
                            o.site
                                .locales
                                .into_iter()
                                .map(|l| (l.code, l.machine))
                                .collect(),
                        );
                    }
                }
                Err(e) => {
                    cols.set(Some(Vec::new()));
                    ui.fail(e)
                }
            }
        })
    };
    // Session d'édition du site (partagée avec l'éditeur : un seul historique).
    let p0 = site.path.clone();
    spawn_local(async move {
        match api::edit_open(&p0).await {
            Ok(o) => state.set(Some(o.state)),
            Err(e) => ui.fail(e),
        }
    });
    reload();
    Effect::new(move |prev: Option<u32>| {
        let n = feed_done.get();
        if prev.is_some_and(|p| p != n) {
            reload();
            if let Some(p) = path.try_get_value() {
                spawn_local(async move {
                    if let Ok(o) = api::edit_open(&p).await
                        && !state.is_disposed()
                    {
                        state.set(Some(o.state));
                    }
                });
            }
        }
        n
    });
    let apply = Callback::new(move |cmd: Command| {
        let Some(p) = path.try_get_value() else {
            return;
        };
        spawn_local(async move {
            let r = api::edit_apply(&p, &cmd, false).await;
            if state.is_disposed() {
                return;
            }
            match r {
                Ok(st) => {
                    state.set(Some(st));
                    reload();
                }
                Err(e) => {
                    ui.fail(e);
                    reload();
                }
            }
        })
    });
    let undo = move || {
        let Some(p) = path.try_get_value() else {
            return;
        };
        spawn_local(async move {
            let r = api::edit_undo(&p).await;
            if state.is_disposed() {
                return;
            }
            match r {
                Ok(st) => {
                    if matches!(st.applied, Some(revel_edit::Command::SetSiteInfo { .. }))
                        && let Ok(o) = api::edit_open(&p).await
                    {
                        ui.site_identity(&o.site);
                    }
                    state.set(Some(st))
                }
                Err(e) => ui.fail(e),
            }
            reload();
        })
    };
    let redo = move || {
        let Some(p) = path.try_get_value() else {
            return;
        };
        spawn_local(async move {
            let r = api::edit_redo(&p).await;
            if state.is_disposed() {
                return;
            }
            match r {
                Ok(st) => {
                    if matches!(st.applied, Some(revel_edit::Command::SetSiteInfo { .. }))
                        && let Ok(o) = api::edit_open(&p).await
                    {
                        ui.site_identity(&o.site);
                    }
                    state.set(Some(st))
                }
                Err(e) => ui.fail(e),
            }
            reload();
        })
    };
    let can_undo = move || state.with(|s| s.as_ref().is_some_and(|s| s.can_undo));
    let can_redo = move || state.with(|s| s.as_ref().is_some_and(|s| s.can_redo));
    // Annuler, rétablir au clavier quand la vue CMS est affichée (hors champs de saisie).
    let on_key = window_event_listener(ev::keydown, move |e: web_sys::KeyboardEvent| {
        if !matches!(ui.route.get_untracked(), Route::Site { tab: Tab::Cms, .. }) {
            return;
        }
        let in_field = document()
            .active_element()
            .is_some_and(|el| crate::keys::is_typing(&el));
        if in_field || !(e.ctrl_key() || e.meta_key()) {
            return;
        }
        match (e.key().to_lowercase().as_str(), e.shift_key()) {
            ("z", false) => undo(),
            ("z", true) | ("y", _) => redo(),
            _ => return,
        }
        e.prevent_default();
    });
    on_cleanup(move || on_key.remove());
    // Fiche demandée par une autre vue dans une autre collection : ouverte après le changement.
    let asked = StoredValue::new(None::<String>);
    Effect::new(move |prev: Option<Option<String>>| {
        let now = current.get();
        // Collection changée (pas à la première lecture : une fiche demandée reste ouverte).
        if prev.is_some_and(|p| p != now) {
            open.set(asked.try_update_value(|a| a.take()).flatten());
            sel_field.set(None);
            query.set(String::new());
            sort.set(None);
        }
        now
    });
    // Langue de travail (3.8) : collection vue dans cette langue.
    let lang = Memo::new(move |_| {
        let code = ui.locale.get()?;
        cols.with(|c| {
            c.as_ref()?
                .iter()
                .any(|c| c.locales.contains_key(&code))
                .then_some(code)
        })
    });
    Effect::new(move |_| {
        if lang.get().is_some() {
            fields_mode.set(false);
        }
    });
    let shown = Memo::new(move |_| {
        let id = current.get()?;
        let c = cols.with(|c| c.as_ref()?.iter().find(|c| c.id == id).cloned())?;
        Some(
            lang.get()
                .and_then(|code| localized(&c, &code))
                .unwrap_or((c, Vec::new())),
        )
    });
    let col = Memo::new(move |_| shown.get().map(|s| s.0));
    let translated = Memo::new(move |_| shown.get().map(|s| s.1).unwrap_or_default());
    // Dossier de la collection affichée dans la langue principale (clés des marques).
    let primary_folder = Memo::new(move |_| {
        let id = current.get()?;
        cols.with(|c| {
            c.as_ref()?
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.folder.clone())
        })
    });
    // Contenus traduits automatiquement, à relire, dans la langue affichée.
    let auto_files = Memo::new(move |_| {
        let (Some(code), Some(folder)) = (lang.get(), primary_folder.get()) else {
            return std::collections::BTreeSet::new();
        };
        let prefix = revel_edit::locale::entry_key(&folder, "");
        marks.with(|m| {
            m.get(&code)
                .map(|keys| {
                    keys.iter()
                        .filter_map(|k| k.strip_prefix(&prefix).map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        })
    });
    let review = Callback::new(move |file: String| {
        if let (Some(code), Some(folder)) = (lang.get_untracked(), primary_folder.get_untracked()) {
            apply.run(Command::MarkMachine {
                locale: code,
                keys: vec![revel_edit::locale::entry_key(&folder, &file)],
                on: false,
            });
        }
    });
    let langs = Memo::new(move |_| {
        cols.with(|c| {
            c.as_ref()
                .and_then(|c| c.first())
                .map(|c| c.locales.keys().cloned().collect::<Vec<_>>())
                .unwrap_or_default()
        })
    });
    // Position gardée pour le retour dans l'onglet (D-172).
    let site_key = site.path.clone();
    Effect::new(move |_| {
        let current = current.get();
        let label = current.as_ref().and_then(|id| {
            cols.with(|c| {
                c.as_ref()?
                    .iter()
                    .find(|c| &c.id == id)
                    .map(|c| c.label.clone().unwrap_or_else(|| c.id.clone()))
            })
        });
        let pos = CmsPos {
            site: site_key.clone(),
            current: current.clone(),
            label,
            open: open.get(),
            fields: fields_mode.get(),
            field: sel_field.get(),
            query: query.get(),
            sort: sort.get(),
            // Autre collection : tableau repris en haut.
            scroll: ui
                .cms_pos
                .with_untracked(|p| {
                    p.as_ref()
                        .filter(|p| p.site == site_key && p.current == current)
                        .map(|p| p.scroll)
                })
                .unwrap_or_default(),
        };
        ui.cms_pos.set(Some(pos));
    });
    // Défilement du tableau rendu une fois les contenus lus.
    let scroll0 = StoredValue::new(Some(saved.scroll));
    Effect::new(move |_| {
        if cols.with(Option::is_none) {
            return;
        }
        let Some((top, left)) = scroll0.get_value() else {
            return;
        };
        scroll0.set_value(None);
        if (top, left) == (0, 0) {
            return;
        }
        request_animation_frame(move || {
            if let Some(el) = table.get_untracked() {
                el.set_scroll_top(top);
                el.set_scroll_left(left);
            }
        });
    });
    let on_scroll = move |_| {
        if let Some(el) = table.get_untracked() {
            let at = (el.scroll_top(), el.scroll_left());
            ui.cms_pos.update_untracked(|p| {
                if let Some(p) = p {
                    p.scroll = at;
                }
            });
        }
    };
    // Contenu demandé par une autre vue (Localisation) : collection et fiche ouvertes.
    Effect::new(move |_| {
        let Some((id, file)) = ui.goto_entry.get() else {
            return;
        };
        // Par l'identifiant de la collection, ou par son dossier (demande venue de l'éditeur).
        let found = cols.with(|c| {
            c.as_ref().and_then(|c| {
                c.iter()
                    .find(|c| c.id == id || c.folder.trim_matches('/') == id.trim_matches('/'))
                    .map(|c| c.id.clone())
            })
        });
        if let Some(id) = found {
            ui.goto_entry.set(None);
            fields_mode.set(false);
            if current.with_untracked(|c| c.as_deref() != Some(id.as_str())) {
                asked.set_value(Some(file.clone()));
            }
            current.set(Some(id));
            open.set(Some(file));
        }
    });
    // Colonnes choisies d'une collection sans schéma (gardées sur cet ordinateur ; avec un
    // schéma, elles sont écrites dans `.pages.yml`, `view.fields`, comme Pages CMS).
    let local_cols = RwSignal::new(None::<Vec<String>>);
    // Largeurs des colonnes réglées à la poignée (px, par champ ; `""` : titre), sur cet ordinateur.
    let widths = RwSignal::new(std::collections::BTreeMap::<String, f64>::new());
    Effect::new(move |_| {
        let id = current.get().unwrap_or_default();
        local_cols.set(
            crate::pref_get(&format!("cms.cols.{id}"))
                .and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok()),
        );
        widths.set(
            crate::pref_get(&format!("cms.colw.{id}"))
                .and_then(|v| serde_json::from_str(&v).ok())
                .unwrap_or_default(),
        );
    });
    // Champ titre et colonnes affichées.
    let layout = Memo::new(move |_| {
        let c = col.get()?;
        let title = primary_of(&c);
        let columns = match local_cols.get().filter(|_| c.schema.is_none()) {
            Some(names) => names
                .iter()
                .filter(|n| Some(*n) != title.as_ref())
                .filter_map(|n| c.fields.iter().find(|f| &f.name == n).cloned())
                .collect(),
            None => columns_of(&c, title.as_ref()),
        };
        Some((title, columns))
    });
    // Colonnes montrées : écrites dans le schéma (ou gardées ici sans schéma) ; aucune colonne :
    // le seul champ principal (sinon Pages CMS et Revel reprendraient les colonnes par défaut).
    let set_columns = move |names: Vec<String>| {
        let Some(c) = col.get_untracked() else {
            return;
        };
        if c.schema.is_none() {
            crate::pref_set(
                &format!("cms.cols.{}", c.id),
                &serde_json::to_string(&names).unwrap_or_default(),
            );
            local_cols.set(Some(names));
            return;
        }
        let mut list = names;
        if list.is_empty()
            && let Some(p) = primary_of(&c)
        {
            list.push(p);
        }
        apply.run(Command::SetCmsCollection {
            folder: c.folder.clone(),
            patch: serde_json::json!({ "view": { "fields": list } }),
        });
    };
    let shown_columns = move || {
        layout.with(|l| {
            l.as_ref()
                .map(|(_, c)| c.iter().map(|f| f.name.clone()).collect::<Vec<_>>())
                .unwrap_or_default()
        })
    };
    let toggle_column = move |name: String| {
        let mut v = layout.with_untracked(|l| {
            l.as_ref()
                .map(|(_, c)| c.iter().map(|f| f.name.clone()).collect::<Vec<_>>())
                .unwrap_or_default()
        });
        if let Some(i) = v.iter().position(|x| *x == name) {
            v.remove(i);
        } else {
            v.push(name);
        }
        set_columns(v);
    };
    // Ordre des colonnes : colonne `name` placée avant `before` (`None` : à la fin).
    let move_column = move |name: String, before: Option<String>| {
        let mut v = shown_columns();
        let Some(i) = v.iter().position(|x| *x == name) else {
            return;
        };
        let item = v.remove(i);
        let j = before
            .and_then(|b| v.iter().position(|x| *x == b))
            .unwrap_or(v.len());
        v.insert(j, item);
        if v != shown_columns() {
            set_columns(v);
        }
    };
    // Décalage d'une colonne d'un cran (menu, clavier).
    let shift_column = move |name: String, d: isize| {
        let v = shown_columns();
        let Some(i) = v.iter().position(|x| *x == name) else {
            return;
        };
        let j = i as isize + d;
        if j < 0 || j as usize >= v.len() {
            return;
        }
        let mut v2 = v.clone();
        v2.swap(i, j as usize);
        set_columns(v2);
    };
    let thumbs_base = crate::library::canvas_base(ui, &ui.site_path().unwrap_or_default());
    let dragged_col = RwSignal::new(None::<String>);
    let drop_col = RwSignal::new(None::<String>);
    provide_context(cmsfields::ColumnPins {
        shown: Signal::derive(shown_columns),
        toggle: Callback::new(toggle_column),
    });
    // Menu des colonnes : chaque champ montré (coché) ou non ; `hide` : colonne cliquée.
    let columns_menu = move |e: &ev::MouseEvent, hide: Option<String>| {
        use crate::ctxmenu::{CtxItem, open as open_menu};
        let Some(c) = col.get_untracked() else {
            return;
        };
        let primary = primary_of(&c);
        let on = shown_columns();
        let mut items = Vec::new();
        if let Some(h) = hide {
            let label = c
                .fields
                .iter()
                .find(|f| f.name == h)
                .map(label_of)
                .unwrap_or_else(|| h.clone());
            let pos = on.iter().position(|x| *x == h);
            let (hl, hr) = (h.clone(), h.clone());
            if pos.is_some_and(|i| i > 0) {
                items.push(
                    CtxItem::new(ui.now("cms-column-left", &[]), move || {
                        shift_column(hl.clone(), -1)
                    })
                    .icon(icons::arrow_left),
                );
            }
            if pos.is_some_and(|i| i + 1 < on.len()) {
                items.push(
                    CtxItem::new(ui.now("cms-column-right", &[]), move || {
                        shift_column(hr.clone(), 1)
                    })
                    .icon(icons::arrow_right),
                );
            }
            items.push(
                CtxItem::new(ui.now("cms-column-hide", &[("name", label)]), move || {
                    toggle_column(h.clone())
                })
                .icon(icons::eye_off),
            );
        }
        for (i, f) in c
            .fields
            .iter()
            .filter(|f| !f.hidden && Some(&f.name) != primary.as_ref())
            .enumerate()
        {
            let n = f.name.clone();
            let mut item = CtxItem::new(label_of(f), move || toggle_column(n.clone()));
            if on.contains(&f.name) {
                item = item.icon(icons::check);
            }
            if i == 0 && !items.is_empty() {
                item = item.sep();
            }
            items.push(item);
        }
        if widths.with_untracked(|w| !w.is_empty()) {
            items.push(
                CtxItem::new(ui.now("cms-column-widths-reset", &[]), move || {
                    widths.set(Default::default());
                    let id = current.get_untracked().unwrap_or_default();
                    crate::pref_set(&format!("cms.colw.{id}"), "{}");
                })
                .icon(icons::reset)
                .sep(),
            );
        }
        open_menu(ui, e, items);
    };
    // Poignée de largeur d'une colonne (bord droit de l'en-tête) ; double-clic : largeur automatique.
    let resizing_col = StoredValue::new(None::<(String, f64, f64)>);
    let col_handle = move |key: String| {
        let (k1, k2) = (key.clone(), key);
        view! {
            <span class="th-resize" role="separator" aria-orientation="vertical" title=ui.t("cms-column-resize")
                on:click=|e: ev::MouseEvent| e.stop_propagation()
                on:pointerdown=move |e: ev::PointerEvent| {
                    e.stop_propagation();
                    crate::dock::capture(&e);
                    let th = e.target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::Element>(t).ok())
                        .and_then(|el| el.closest("th").ok().flatten());
                    let w0 = th.map(|t| t.get_bounding_client_rect().width()).unwrap_or(160.0);
                    // Colonnes sans largeur : figées à leur largeur affichée, pour que seule celle-ci change.
                    if widths.with_untracked(|w| w.is_empty())
                        && let Some(table) = document().query_selector(".cms-table").ok().flatten()
                    {
                        let ths = table.query_selector_all("thead th[data-col]").ok();
                        let mut m = std::collections::BTreeMap::new();
                        if let Some(list) = ths {
                            for i in 0..list.length() {
                                if let Some(el) = list.item(i).and_then(|n| wasm_bindgen::JsCast::dyn_into::<web_sys::Element>(n).ok()) {
                                    m.insert(el.get_attribute("data-col").unwrap_or_default(), el.get_bounding_client_rect().width().round());
                                }
                            }
                        }
                        widths.set(m);
                    }
                    resizing_col.set_value(Some((k1.clone(), f64::from(e.client_x()), w0)));
                    crate::dock::dragging_cursor(Some("col-resize"));
                }
                on:pointermove=move |e: ev::PointerEvent| {
                    let Some((k, x0, w0)) = resizing_col.get_value() else { return };
                    let w = (w0 + f64::from(e.client_x()) - x0).clamp(60.0, 900.0).round();
                    widths.update(|m| { m.insert(k, w); });
                }
                on:pointerup=move |_| {
                    if resizing_col.get_value().is_some() {
                        resizing_col.set_value(None);
                        crate::dock::dragging_cursor(None);
                        let id = current.get_untracked().unwrap_or_default();
                        crate::pref_set(&format!("cms.colw.{id}"), &serde_json::to_string(&widths.get_untracked()).unwrap_or_default());
                    }
                }
                on:dblclick=move |e: ev::MouseEvent| {
                    e.stop_propagation();
                    widths.update(|m| { m.remove(&k2); });
                    let id = current.get_untracked().unwrap_or_default();
                    crate::pref_set(&format!("cms.colw.{id}"), &serde_json::to_string(&widths.get_untracked()).unwrap_or_default());
                }></span>
        }
    };
    let width_style = move |key: &str| {
        widths.with(|m| {
            m.get(key)
                .map(|w| format!("width:{w}px;min-width:{w}px;max-width:{w}px"))
        })
    };
    let sorting = Memo::new(move |_| {
        sort.get().unwrap_or_else(|| {
            col.with(|c| {
                let v = c.as_ref()?.view.as_ref()?;
                Some((v.sort.clone()?, v.descending))
            })
        })
    });
    let rows = Memo::new(move |_| {
        let Some(c) = col.get() else {
            return Vec::new();
        };
        let title = layout.get().and_then(|l| l.0);
        let q = query.get().trim().to_lowercase();
        let mut list: Vec<CmsEntry> = c
            .entries
            .into_iter()
            .filter(|e| {
                q.is_empty()
                    || e.file.to_lowercase().contains(&q)
                    || e.data.to_string().to_lowercase().contains(&q)
            })
            .collect();
        if let Some((field, desc)) = sorting.get() {
            let key = |e: &CmsEntry| -> String {
                if Some(&field) == title.as_ref() {
                    entry_title(e, &title).to_lowercase()
                } else {
                    match e.data.get(&field) {
                        Some(Value::Number(n)) => format!("{:020.6}", n.as_f64().unwrap_or(0.0)),
                        Some(Value::String(s)) => s.to_lowercase(),
                        Some(v) => v.to_string(),
                        None => String::new(),
                    }
                }
            };
            list.sort_by_key(key);
            if desc {
                list.reverse();
            }
        }
        list
    });
    let sort_by = move |field: String| {
        let next = match sorting.get_untracked() {
            Some((f, false)) if f == field => Some((f, true)),
            Some((f, true)) if f == field => None,
            _ => Some((field, false)),
        };
        sort.set(Some(next));
    };
    let sort_mark = move |field: &str| {
        sorting.with(|s| match s {
            Some((f, false)) if f == field => "↑",
            Some((f, true)) if f == field => "↓",
            _ => "",
        })
    };
    let goto = move |url: String| {
        ui.goto_page.set(Some(url));
        ui.tab(Tab::Editor);
    };
    // Nouveau contenu : titre demandé ; nom de fichier et valeurs d'après le schéma.
    let new_entry = move |_| {
        let Some(c) = col.get_untracked() else {
            return;
        };
        let primary = layout
            .get_untracked()
            .and_then(|l| l.0)
            .unwrap_or_else(|| "title".into());
        let label = c
            .fields
            .iter()
            .find(|f| f.name == primary && f.label.is_some())
            .map(label_of)
            .unwrap_or_else(|| ui.now("cms-entry-title", &[]));
        ui.ask.set(Some(Ask::input(
            ui.now("cms-entry-new", &[]),
            label,
            String::new(),
            ui.now("action-create", &[]),
            move |title| {
                let (file, data) = new_entry_data(&c, &primary, &title);
                open.set(Some(file.clone()));
                apply.run(Command::CreateEntry {
                    folder: c.folder.clone(),
                    file,
                    data,
                    body: String::new(),
                });
            },
        )));
    };
    // Nouvelle collection : nom demandé ; identifiant et dossier (à côté des autres collections)
    // tirés du nom ; champs de départ : titre et adresse ; ouverte dans « Champs ».
    // Dossier de contenus repris d'un autre site, qu'aucune collection ne lit : proposé (ses
    // champs sont déduits des contenus).
    let new_collection = move |_: ()| {
        let existing = cols.get_untracked().unwrap_or_default();
        let path = path.get_value();
        leptos::task::spawn_local(async move {
            let folders = crate::api::cms_folders(&path).await.unwrap_or_default();
            // Document du site : modèle des pages de la collection créé avec elle.
            let doc = crate::api::edit_open(&path).await.ok().map(|o| o.site);
            let chosen = RwSignal::new(String::new());
            let mut ask = Ask::input(
                ui.now("cms-collection-new", &[]),
                ui.now("cms-collection-name", &[]),
                String::new(),
                ui.now("action-create", &[]),
                move |label| {
                    let label = label.trim().to_string();
                    if label.is_empty() {
                        return;
                    }
                    let slug = cmsfields::slugify(&label);
                    let mut ids: Vec<String> = site_ids.get_value();
                    ids.extend(existing.iter().map(|c| c.id.clone()));
                    ids.extend(existing.iter().filter_map(|c| c.schema.clone()));
                    let base_id = slug.replace('-', "_");
                    let mut id = base_id.clone();
                    let mut n = 2;
                    while ids.contains(&id) {
                        id = format!("{base_id}_{n}");
                        n += 1;
                    }
                    // Dossier parent commun des collections (`src/content`), sinon `content`.
                    let parents: Vec<String> = existing
                        .iter()
                        .filter_map(|c| c.folder.rsplit_once('/').map(|(p, _)| p.to_string()))
                        .collect();
                    let base = parents
                        .first()
                        .filter(|p| parents.iter().all(|x| x == *p))
                        .or(parents.first())
                        .cloned()
                        .unwrap_or_else(|| "content".into());
                    let picked = chosen.get_untracked();
                    let mut folder = format!("{base}/{slug}");
                    let mut n = 2;
                    while existing.iter().any(|c| c.folder == folder) {
                        folder = format!("{base}/{slug}-{n}");
                        n += 1;
                    }
                    if !picked.is_empty() {
                        folder = picked;
                    }
                    let fields = serde_json::json!([
                        { "name": "title", "label": ui.now("cms-new-title", &[]), "type": "string", "required": true },
                        {
                            "name": "slug",
                            "label": ui.now("cms-new-slug", &[]),
                            "type": "string",
                            "required": true,
                            "pattern": "^[a-z0-9]+(?:-[a-z0-9]+)*$",
                            "description": ui.now("cms-new-slug-help", &[]),
                        }
                    ]);
                    // Une collection donne des pages : chaque contenu a la sienne, faite d'un même
                    // modèle (créé ici, modifiable dans Pages).
                    let create = Command::CreateCmsCollection {
                        id: id.clone(),
                        label,
                        folder: folder.clone(),
                        fields,
                    };
                    let cmd = match &doc {
                        Some(d) => {
                            let layout = revel_edit::make::collection_template(d, &id, "title");
                            let lid = layout.id.clone();
                            Command::Batch {
                                commands: vec![
                                    create,
                                    Command::AddLayout {
                                        layout,
                                        index: None,
                                    },
                                    Command::SetCollectionPages {
                                        id: id.clone(),
                                        path: Some(format!("/{slug}/{{{{ slug }}}}/")),
                                        layout: Some(lid),
                                    },
                                ],
                            }
                        }
                        _ => create,
                    };
                    apply.run(cmd);
                    current.set(Some(id));
                    fields_mode.set(true);
                },
            );
            if !folders.is_empty() {
                let mut options = vec![(
                    String::new(),
                    ui.now("cms-collection-folder-new", &[]),
                    String::new(),
                )];
                options.extend(folders.into_iter().map(|f| {
                    let name = f.folder.rsplit('/').next().unwrap_or(&f.folder).to_string();
                    let label = ui.now(
                        "cms-collection-folder-existing",
                        &[("folder", f.folder.clone()), ("count", f.count.to_string())],
                    );
                    (
                        f.folder,
                        label,
                        crate::site::capitalize(&name.replace(['-', '_'], " ")),
                    )
                }));
                ask = ask.with_choice(ui.now("cms-collection-folder", &[]), options, chosen);
            }
            let _ = ui.ask.try_set(Some(ask));
        });
    };
    let delete = Callback::new(move |(folder, file, title): (String, String, String)| {
        ui.ask.set(Some(
            Ask::confirm(
                ui.now("cms-delete-title", &[("name", title)]),
                Some(ui.now("cms-delete-body", &[])),
                ui.now("action-delete", &[]),
                move || {
                    open.set(None);
                    apply.run(Command::WriteEntry {
                        folder: folder.clone(),
                        file: file.clone(),
                        text: None,
                    });
                },
            )
            .danger(),
        ));
    });

    // Menus contextuels : contenu (ouvrir, page, supprimer), collection.
    let row_menu = move |e: &ev::MouseEvent,
                         file: String,
                         url: Option<String>,
                         label: String,
                         entry: CmsEntry| {
        use crate::ctxmenu::{CtxItem, open as open_menu};
        let folder =
            col.with_untracked(|c| c.as_ref().map(|c| c.folder.clone()).unwrap_or_default());
        let archived = is_draft(&entry);
        let archive = archive_command(folder.clone(), &entry, !archived);
        let f2 = file.clone();
        let mut items = vec![
            CtxItem::new(ui.now("cms-entry-open", &[]), move || {
                open.set(Some(f2.clone()))
            })
            .icon(icons::edit),
        ];
        if let Some(u) = url {
            items.push(
                CtxItem::new(ui.now("cms-open-page", &[]), move || goto(u.clone()))
                    .icon(icons::external),
            );
        }
        items.push(if archived {
            CtxItem::new(ui.now("cms-unarchive", &[]), move || {
                apply.run(archive.clone())
            })
            .icon(icons::unarchive)
            .sep()
        } else {
            CtxItem::new(ui.now("cms-archive", &[]), move || {
                apply.run(archive.clone())
            })
            .icon(icons::archive)
            .sep()
        });
        items.push(
            CtxItem::new(ui.now("action-delete", &[]), move || {
                delete.run((folder.clone(), file.clone(), label.clone()))
            })
            .icon(icons::trash)
            .danger(),
        );
        open_menu(ui, e, items);
    };
    // Modèle des pages de la collection (gabarit commun, D-28) : page interne de Revel, ouverte
    // dans l'éditeur sur un contenu d'exemple qui réunit tous les champs de la collection
    // (remplis ou non dans ses contenus). Créé au besoin. Les modifications s'appliquent à toutes
    // ses pages, sauf celles qui ont un design propre.
    let busy_template = RwSignal::new(false);
    let edit_template = move |id: String| {
        let Some(p) = path.try_get_value() else {
            return;
        };
        if busy_template.get_untracked() {
            return;
        }
        busy_template.set(true);
        spawn_local(async move {
            let run = async {
                let o = api::edit_open(&p).await?;
                let d = o.site;
                let Some(model) = d.collections.iter().find(|x| x.id == id).cloned() else {
                    return Ok(false);
                };
                if model.layout.is_none() || model.path.is_none() {
                    let layout = revel_edit::make::collection_template(&d, &id, "title");
                    let lid = layout.id.clone();
                    let base = model.folder.rsplit('/').next().unwrap_or(&id).to_string();
                    let cmd = Command::Batch {
                        commands: vec![
                            Command::AddLayout {
                                layout,
                                index: None,
                            },
                            Command::SetCollectionPages {
                                id: id.clone(),
                                path: model
                                    .path
                                    .clone()
                                    .or_else(|| Some(format!("/{base}/{{{{ slug }}}}/"))),
                                layout: Some(model.layout.clone().unwrap_or(lid)),
                            },
                        ],
                    };
                    let st = api::edit_apply(&p, &cmd, false).await?;
                    if !state.is_disposed() {
                        state.set(Some(st));
                    }
                }
                Ok::<_, revel_protocol::Failure>(true)
            };
            let r = run.await;
            if busy_template.is_disposed() {
                return;
            }
            busy_template.set(false);
            match r {
                Ok(true) => {
                    goto(revel_model::template_page(&id));
                    ui.from_cms.set(true);
                }
                Ok(false) => {}
                Err(e) => ui.fail(e),
            }
        });
    };
    let col_menu = move |e: &ev::MouseEvent, id: String| {
        use crate::ctxmenu::{CtxItem, open as open_menu};
        let (a, b, t) = (id.clone(), id.clone(), id);
        let items = vec![
            CtxItem::new(ui.now("cms-template-edit", &[]), move || {
                current.set(Some(t.clone()));
                edit_template(t.clone());
            })
            .icon(icons::template),
            CtxItem::new(ui.now("cms-entry-new", &[]), move || {
                current.set(Some(a.clone()));
                fields_mode.set(false);
            })
            .icon(icons::database),
            CtxItem::new(ui.now("cms-fields-edit", &[]), move || {
                current.set(Some(b.clone()));
                fields_mode.set(true);
            })
            .icon(icons::list),
            CtxItem::new(
                ui.now("cms-collection-new", &[]),
                move || new_collection(()),
            )
            .icon(icons::plus)
            .sep(),
        ];
        open_menu(ui, e, items);
    };
    // Largeur du volet, réglée à la poignée et gardée d'une session à l'autre pour chacun de ses
    // états (fiche d'un contenu, champ du schéma, D-239) : en passant de l'un à l'autre, le volet
    // glisse vers la largeur retenue ; double-clic : largeur par défaut de l'état montré.
    let width_key = move || {
        if fields_mode.get_untracked() {
            "cms.field_w"
        } else {
            "cms.item_w"
        }
    };
    let read_w = |key: &str| {
        crate::pref_get(key)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(ITEM_W)
            .clamp(ITEM_MIN, ITEM_MAX)
    };
    let item_w = RwSignal::new(read_w(width_key()));
    Effect::new(move |prev: Option<bool>| {
        let fields = fields_mode.get();
        if prev.is_some_and(|p| p != fields) {
            item_w.set(read_w(width_key()));
        }
        fields
    });
    let set_item_w = move |w: f64| {
        let w = w.clamp(ITEM_MIN, ITEM_MAX).round();
        item_w.set(w);
        crate::pref_set(width_key(), &w.to_string());
    };
    let resizing = StoredValue::new(None::<(f64, f64)>);
    let dragging = RwSignal::new(false);
    // Fiche ouverte (pas à chaque contenu choisi) : le volet entre en glissant (D-240).
    let has_item = move || {
        if fields_mode.get() {
            sel_field.with(Option::is_some)
        } else {
            open.with(Option::is_some)
        }
    };
    let entering = RwSignal::new(false);
    Effect::new(move |prev: Option<bool>| {
        let now = has_item();
        if prev == Some(false) && now {
            entering.set(true);
            set_timeout(
                move || {
                    let _ = entering.try_set(false);
                },
                std::time::Duration::from_millis(260),
            );
        }
        now
    });
    let drag_to = move |x: f64| {
        let Some((x0, w0)) = resizing.get_value() else {
            return;
        };
        // Pas plus que ce qui laisse la liste lisible.
        let room = window()
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1600.0)
            - 220.0
            - 360.0;
        item_w.set((w0 - (x - x0)).clamp(ITEM_MIN, ITEM_MAX.min(room.max(ITEM_MIN))));
    };
    view! {
        <div class="cms" class:has-item=has_item class:is-entering=move || entering.get()
            class:is-fields=move || fields_mode.get()
            class:is-resizing=move || dragging.get()
            style:--cms-item-w=move || format!("{}px", item_w.get())>
            <div class="cms-resize" role="separator" aria-orientation="vertical" tabindex="0"
                aria-label=ui.t("cms-panel-resize") title=ui.t("cms-panel-resize")
                aria-valuemin=ITEM_MIN aria-valuemax=ITEM_MAX aria-valuenow=move || item_w.get()
                on:pointerdown=move |e: ev::PointerEvent| {
                    crate::dock::capture(&e);
                    resizing.set_value(Some((f64::from(e.client_x()), item_w.get_untracked())));
                    dragging.set(true);
                    crate::dock::dragging_cursor(Some("col-resize"));
                }
                on:pointermove=move |e: ev::PointerEvent| drag_to(f64::from(e.client_x()))
                on:pointerup=move |e: ev::PointerEvent| {
                    if resizing.get_value().is_some() {
                        // Position finale appliquée même si des déplacements n'ont pas été reçus.
                        drag_to(f64::from(e.client_x()));
                        resizing.set_value(None);
                        dragging.set(false);
                        crate::dock::dragging_cursor(None);
                        set_item_w(item_w.get_untracked());
                    }
                }
                on:pointercancel=move |_| { resizing.set_value(None); dragging.set(false); crate::dock::dragging_cursor(None); }
                on:dblclick=move |_| set_item_w(ITEM_W)
                on:keydown=move |e: ev::KeyboardEvent| {
                    let step = if e.shift_key() { 64.0 } else { 16.0 };
                    match e.key().as_str() {
                        "ArrowLeft" => { e.prevent_default(); set_item_w(item_w.get_untracked() + step) }
                        "ArrowRight" => { e.prevent_default(); set_item_w(item_w.get_untracked() - step) }
                        _ => {}
                    }
                }></div>
            <aside class="cms-cols">
                <p class="cms-cols-title">{ui.t("cms-collections")}</p>
                <div class="cms-cols-list">
                    {move || cols.get().map(|list| {
                        if list.is_empty() {
                            return view! { <p class="panel-empty muted">{ui.t("cms-none")}</p> }.into_any();
                        }
                        list.into_iter().map(|c| {
                            let (id, id2) = (c.id.clone(), c.id.clone());
                            view! {
                                <button class="cms-col" class:is-on=move || current.get().as_deref() == Some(id.as_str())
                                    data-collection=c.id.clone() title=c.folder.clone()
                                    on:contextmenu={ let id = c.id.clone(); move |e: ev::MouseEvent| col_menu(&e, id.clone()) }
                                    on:click=move |_| current.set(Some(id2.clone()))>
                                    <span class="list-icon">{icons::database()}</span>
                                    <span class="list-label">{col_label(&c)}</span>
                                    <span class="list-count">{c.entries.len()}</span>
                                </button>
                            }
                        }).collect_view().into_any()
                    })}
                </div>
                <footer class="panel-foot">
                    <span class="panel-foot-text muted"></span>
                    <button class="icon-btn icon-btn--small cms-col-new" title=ui.t("cms-collection-new")
                        aria-label=ui.t("cms-collection-new") on:click=move |_| new_collection(())>{icons::plus()}</button>
                </footer>
            </aside>
            <section class="cms-main">
                {move || col.get().map(|c| view! {
                    <header class="cms-head">
                        <div class="cms-title">
                            <h1 title=c.folder.clone()>{col_label(&c)}</h1>
                            <span class="muted path" title=c.folder.clone()>{c.folder.clone()}</span>
                        </div>
                        <Show when=move || !fields_mode.get()>
                            <label class="panel-search cms-search">
                                {icons::search()}
                                <input type="search" placeholder=ui.t("cms-search") aria-label=ui.t("cms-search")
                                    prop:value=move || query.get() on:input=move |e| query.set(event_target_value(&e))/>
                            </label>
                        </Show>
                        {move || (!langs.get().is_empty()).then(|| view! {
                            <div class="select cms-locale" class:is-other=move || lang.get().is_some() title=ui.t("cms-locale-help")>
                                {icons::globe()}
                                <select class="input" aria-label=ui.t("editor-locale")
                                    on:change=move |e| {
                                        let v = event_target_value(&e);
                                        ui.locale.set((!v.is_empty()).then_some(v));
                                    }>
                                    <option value="" selected=move || lang.get().is_none()>{move || revel_model::language_name(&site_locale.get_value())}</option>
                                    {langs.get().into_iter().map(|code| {
                                        let c2 = code.clone();
                                        let label = revel_model::language_name(&code);
                                        view! { <option value=code selected=move || lang.get().as_deref() == Some(c2.as_str())>{label}</option> }
                                    }).collect_view()}
                                </select>
                            </div>
                        })}
                        <button class="icon-btn" title=ui.t("editor-undo") aria-label=ui.t("editor-undo")
                            prop:disabled=move || !can_undo() on:click=move |_| undo()>{icons::undo()}</button>
                        <button class="icon-btn" title=ui.t("editor-redo") aria-label=ui.t("editor-redo")
                            prop:disabled=move || !can_redo() on:click=move |_| redo()>{icons::redo()}</button>
                        <button class="btn cms-fields-btn" class:is-on=move || fields_mode.get()
                            aria-pressed=move || fields_mode.get().to_string()
                            title=move || ui.tx(if lang.get().is_some() { "cms-locale-shared" } else { "cms-fields-help" }, &[])
                            prop:disabled=move || lang.get().is_some()
                            on:click=move |_| fields_mode.update(|m| *m = !*m)>
                            {icons::database()}<span class="btn-label">{ui.t("cms-fields-edit")}</span>
                        </button>
                        <crate::feeds::FeedButton state=feed_state path=path collection=Signal::derive(move || current.get())
                            done=feed_done
                            disabled=Signal::derive(move || lang.get().is_some())
                            revision=Signal::derive(move || state.with(|s| s.as_ref().map(|s| s.revision)))/>
                        <button class="btn cms-template-btn" title=ui.t("cms-template-help")
                            prop:disabled=move || busy_template.get()
                            on:click=move |_| if let Some(id) = current.get_untracked() { edit_template(id) }>
                            {icons::template()}<span class="btn-label">{ui.t("cms-template")}</span>
                        </button>
                        {move || if fields_mode.get() {
                            view! { <NewField col=col cols=Signal::derive(move || cols.get()) apply=apply selected=sel_field/> }.into_any()
                        } else {
                            view! {
                                <button class="btn btn--primary cms-new" on:click=new_entry aria-label=ui.t("cms-entry-new")
                                    prop:disabled=move || lang.get().is_some()
                                    title=move || lang.get().map(|_| ui.tx("cms-locale-shared", &[])).unwrap_or_else(|| ui.now("cms-entry-new", &[]))>
                                    {icons::plus()}<span class="btn-label">{ui.t("cms-entry-new")}</span>
                                </button>
                            }.into_any()
                        }}
                    </header>
                })}
                <div class="cms-table-wrap" node_ref=table on:scroll=on_scroll>
                    {move || match (cols.get().is_none(), layout.get()) {
                        (false, Some(_)) if fields_mode.get() => view! {
                            <SchemaList col=col selected=sel_field apply=apply/>
                        }.into_any(),
                        (true, _) => view! { <p class="muted cms-wait">{ui.t("editor-loading")}</p> }.into_any(),
                        (false, None) => ().into_any(),
                        (false, Some((title, columns))) => {
                            let tkey = title.clone().unwrap_or_default();
                            let tkey2 = tkey.clone();
                            view! {
                                <table class="table cms-table" class:is-sized=move || widths.with(|w| !w.is_empty())>
                                    <thead><tr on:contextmenu=move |e: ev::MouseEvent| columns_menu(&e, None)>
                                        <th class="cms-th-title" data-col="" style=move || width_style("")>
                                            <button class="th-sort" on:click=move |_| sort_by(tkey.clone())>
                                                {title.as_ref().and_then(|t| col.get().and_then(|c| c.fields.into_iter().find(|f| &f.name == t))).map(|f| label_of(&f)).unwrap_or_else(|| ui.tx("cms-file", &[]))}
                                                <span class="th-mark">{move || sort_mark(&tkey2)}</span>
                                            </button>
                                            {col_handle(String::new())}
                                        </th>
                                        {columns.iter().map(|f| {
                                            let (n1, n2, n3, n4, n5) = (f.name.clone(), f.name.clone(), f.name.clone(), f.name.clone(), f.name.clone());
                                            view! {
                                                <th data-col=n3.clone() style=move || width_style(&n4) draggable="true"
                                                    title=ui.t("cms-column-drag")
                                                    class:is-dragged={let n = n3.clone(); move || dragged_col.with(|d| d.as_deref() == Some(n.as_str()))}
                                                    class:is-drop-before={let n = n3.clone(); move || drop_col.with(|d| d.as_deref() == Some(n.as_str())) && dragged_col.with(|d| d.as_deref() != Some(n.as_str()))}
                                                    on:dragstart={let n = n3.clone(); move |e: ev::DragEvent| {
                                                        // Largeur changée à la poignée : pas un déplacement.
                                                        if resizing_col.with_value(Option::is_some) {
                                                            e.prevent_default();
                                                            return;
                                                        }
                                                        if let Some(dt) = e.data_transfer() {
                                                            dt.set_effect_allowed("move");
                                                            let _ = dt.set_data("text/plain", &n);
                                                        }
                                                        dragged_col.set(Some(n.clone()));
                                                    }}
                                                    on:dragover={let n = n3.clone(); move |e: ev::DragEvent| {
                                                        if dragged_col.with_untracked(Option::is_some) {
                                                            e.prevent_default();
                                                            drop_col.set(Some(n.clone()));
                                                        }
                                                    }}
                                                    on:drop={let n = n3.clone(); move |e: ev::DragEvent| {
                                                        e.prevent_default();
                                                        if let Some(d) = dragged_col.get_untracked() { move_column(d, Some(n.clone())) }
                                                        dragged_col.set(None);
                                                        drop_col.set(None);
                                                    }}
                                                    on:dragend=move |_| { dragged_col.set(None); drop_col.set(None); }
                                                    on:contextmenu=move |e: ev::MouseEvent| columns_menu(&e, Some(n5.clone()))>
                                                    <button class="th-sort" on:click=move |_| sort_by(n1.clone())>
                                                        {label_of(f)}<span class="th-mark">{move || sort_mark(&n2)}</span>
                                                    </button>
                                                    {col_handle(f.name.clone())}
                                                </th>
                                            }
                                        }).collect_view()}
                                        <th class="col-actions" class:is-drop-before=move || drop_col.with(|d| d.as_deref() == Some(""))
                                            on:dragover=move |e: ev::DragEvent| if dragged_col.with_untracked(Option::is_some) { e.prevent_default(); drop_col.set(Some(String::new())); }
                                            on:drop=move |e: ev::DragEvent| {
                                                e.prevent_default();
                                                if let Some(d) = dragged_col.get_untracked() { move_column(d, None) }
                                                dragged_col.set(None);
                                                drop_col.set(None);
                                            }>
                                            <button class="icon-btn icon-btn--small cms-cols-btn" title=ui.t("cms-columns") aria-label=ui.t("cms-columns")
                                                on:click=move |e: ev::MouseEvent| columns_menu(&e, None)>{icons::columns()}</button>
                                        </th>
                                    </tr></thead>
                                    <tbody>
                                        {move || {
                                            let title = title.clone();
                                            let columns = columns.clone();
                                            let labels: Vec<Option<HashMap<String, String>>> = cols.with(|all| {
                                                let all = all.as_deref().unwrap_or_default();
                                                columns.iter().map(|f| value_labels(all, f)).collect()
                                            });
                                            let list = rows.get();
                                            if list.is_empty() {
                                                return view! {
                                                    <tr><td class="muted cms-empty" colspan=(columns.len() + 2).to_string()>
                                                        <p>{ui.t("cms-no-entries")}</p>
                                                        <p class="cms-empty-actions">
                                                            <button class="btn btn--small" on:click=move |_| if let Some(id) = current.get_untracked() { edit_template(id) }>
                                                                {icons::template()}{ui.t("cms-template-edit")}</button>
                                                        </p>
                                                        <div class="cms-empty-help">{icons::note_tip(ui.tx("cms-template-help", &[]))}</div>
                                                    </td></tr>
                                                }.into_any();
                                            }
                                            list.into_iter().map(|e| {
                                                let file = e.file.clone();
                                                let f2 = e.file.clone();
                                                let url = e.url.clone();
                                                let draft = is_draft(&e);
                                                view! {
                                                    <tr class="row-link" class:is-archived=draft class:is-on=move || open.get().as_deref() == Some(f2.as_str())
                                                        data-entry=e.file.clone()
                                                        on:contextmenu={
                                                            let (file, url, label, whole) = (e.file.clone(), e.url.clone(), entry_title(&e, &title), e.clone());
                                                            move |ev: ev::MouseEvent| row_menu(&ev, file.clone(), url.clone(), label.clone(), whole.clone())
                                                        }
                                                        on:click=move |_| open.set(Some(file.clone()))>
                                                        <td class="strong cms-td-title" style=move || width_style("")><div class="cms-title-cell">
                                                            <span class="cms-cell" title=entry_title(&e, &title)>{entry_title(&e, &title)}</span>
                                                            {draft.then(|| view! { <span class="chip chip--archived" title=ui.t("cms-archived-help")>{ui.t("cms-archived")}</span> })}
                                                            {
                                                                // Autre langue : point bleu (traduit) ou orange (contenu de la
                                                                // langue principale), comme les valeurs propres et héritées ;
                                                                // violet : traduction automatique à relire.
                                                                let f3 = e.file.clone();
                                                                move || lang.get().map(|_| {
                                                                    let done = translated.with(|t| t.contains(&f3));
                                                                    let auto = done && auto_files.with(|a| a.contains(&f3));
                                                                    view! {
                                                                        <span class="loc-dot" class:is-done=done class:is-auto=auto
                                                                            title=ui.t(if auto { "locales-review-help" } else if done { "cms-translated-help" } else { "cms-untranslated-help" })></span>
                                                                    }
                                                                })
                                                            }
                                                        </div></td>
                                                        {columns.iter().zip(&labels).map(|(f, l)| {
                                                            let k = f.name.clone();
                                                            // Image : vignette, adresse au survol.
                                                            let img = image_of(f, e.data.get(&f.name));
                                                            match img {
                                                                Some(path) => view! {
                                                                    <td class="muted cms-td-image" style=move || width_style(&k)>
                                                                        <span class="cms-thumb" title=path.clone() data-path=path.clone()>
                                                                            {
                                                                                let p2 = path.clone();
                                                                                move || thumbs_base.get().map(|b| view! {
                                                                                    <img src=crate::library::thumb_src(&b, &p2) alt="" loading="lazy" onerror="this.style.visibility='hidden'"/>
                                                                                })
                                                                            }
                                                                        </span>
                                                                    </td>
                                                                }.into_any(),
                                                                None => view! {
                                                                    <td class="muted" style=move || width_style(&k)><span class="cms-cell">{cell(ui, f, e.data.get(&f.name), l.as_ref())}</span></td>
                                                                }.into_any(),
                                                            }
                                                        }).collect_view()}
                                                        <td class="col-actions">
                                                            {url.map(|u| view! {
                                                                <button class="icon-btn icon-btn--small" title=ui.t("cms-open-page") aria-label=ui.t("cms-open-page")
                                                                    on:click=move |ev| { ev.stop_propagation(); goto(u.clone()) }>{icons::edit()}</button>
                                                            })}
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view().into_any()
                                        }}
                                    </tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
                <footer class="cms-foot muted">
                    {move || col.get().map(|c| {
                        if fields_mode.get() {
                            return ui.tx("cms-fields-count", &[("count", c.fields.len().to_string())]);
                        }
                        let shown = rows.with(|r| r.len());
                        let total = c.entries.len();
                        if shown == total {
                            ui.tx("site-entries", &[("count", crate::num(total as f64, 0))])
                        } else {
                            ui.tx("cms-shown", &[("shown", shown.to_string()), ("total", total.to_string())])
                        }
                    })}
                </footer>
            </section>
            {move || if fields_mode.get() {
                sel_field.get().map(|name| view! {
                    <FieldSettings col=col cols=Signal::derive(move || cols.get()) name=name apply=apply
                        close=Callback::new(move |()| sel_field.set(None))/>
                }.into_any())
            } else {
                open.get().map(|file| view! {
                    <EntryForm file=file.clone() col=col cols=Signal::derive(move || cols.get()) title=Signal::derive(move || layout.get().and_then(|l| l.0))
                        auto=Signal::derive({ let f = file.clone(); move || auto_files.with(|a| a.contains(&f)) })
                        review=review
                        apply=apply delete=delete close=Callback::new(move |()| open.set(None)) goto=Callback::new(goto)/>
                }.into_any())
            }}
        </div>
    }
}

/// Fiche d'un contenu : chaque champ du schéma modifiable (valeur écrite à la sortie du champ),
/// texte, suppression, ouverture de la page dans l'éditeur ; champs cachés et valeurs hors du
/// schéma repliés en bas. La fiche n'est pas reconstruite quand les données sont relues : le
/// champ en cours de saisie garde le focus.
#[component]
fn EntryForm(
    file: String,
    col: Memo<Option<CmsCollection>>,
    cols: Cols,
    title: Signal<Option<String>>,
    /// Traduction automatique à relire (autre langue, D-36).
    auto: Signal<bool>,
    review: Callback<String>,
    apply: Callback<Command>,
    delete: Callback<(String, String, String)>,
    close: Callback<()>,
    goto: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let file = StoredValue::new(file);
    let entry = Memo::new(move |_| {
        col.with(|c| {
            c.as_ref()?
                .entries
                .iter()
                .find(|e| e.file == file.get_value())
                .cloned()
        })
    });
    let folder =
        move || col.with_untracked(|c| c.as_ref().map(|c| c.folder.clone()).unwrap_or_default());
    let fields: Vec<CmsField> =
        col.with_untracked(|c| c.as_ref().map(|c| c.fields.clone()).unwrap_or_default());
    // Valeurs hors du schéma (gardées telles quelles, comme le fait Pages CMS).
    let extra: Vec<CmsField> = entry.with_untracked(|e| {
        e.as_ref()
            .and_then(|e| e.data.as_object())
            .map(|m| {
                m.keys()
                    // Date donnée par le flux : repère interne, montré sous le champ « date ».
                    .filter(|k| !fields.iter().any(|f| &f.name == *k) && *k != "feed_date")
                    .map(|k| CmsField {
                        name: k.clone(),
                        ..Default::default()
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    // Champ `body` du schéma (Pages CMS) : c'est le texte du contenu, un seul éditeur (audit M10).
    let body_label = fields
        .iter()
        .find(|f| f.name == "body")
        .map(|f| f.label.clone().unwrap_or_else(|| f.name.clone()));
    let (shown, mut more): (Vec<CmsField>, Vec<CmsField>) =
        fields.into_iter().partition(|f| !f.hidden);
    more.retain(|f| f.name != "body");
    more.extend(extra);
    let set = move |key: String, value: Option<Value>| {
        // Rien à écrire si la valeur n'a pas changé.
        let old = entry.with_untracked(|e| e.as_ref().and_then(|e| e.data.get(&key).cloned()));
        if old == value {
            return;
        }
        let set_field = Command::SetEntryField {
            folder: folder(),
            file: file.get_value(),
            key: key.clone(),
            value: value.clone(),
        };
        // Adresse de la page changée (slug) d'un contenu publié : l'ancienne adresse redirige
        // vers la nouvelle (liens et partages gardés), dans la même étape d'annulation.
        let old_url = entry.with_untracked(|e| e.as_ref().and_then(|e| e.url.clone()));
        let (Some(old_slug), Some(new_slug), Some(old_url), Some(p)) = (
            old.as_ref().and_then(Value::as_str).map(str::to_string),
            value.as_ref().and_then(Value::as_str).map(str::to_string),
            old_url,
            ui.site_path(),
        ) else {
            apply.run(set_field);
            return;
        };
        let new_url = old_url.replacen(&format!("/{old_slug}/"), &format!("/{new_slug}/"), 1);
        if key != "slug" || new_slug.trim().is_empty() || new_url == old_url {
            apply.run(set_field);
            return;
        }
        spawn_local(async move {
            let mut redirects = api::edit_open(&p)
                .await
                .map(|o| o.site.redirects)
                .unwrap_or_default();
            redirects.retain(|r| r.from != old_url);
            // Une redirection vers l'ancienne adresse suit la nouvelle.
            for r in redirects.iter_mut().filter(|r| r.to == old_url) {
                r.to = new_url.clone();
            }
            redirects.push(revel_model::Redirect {
                from: old_url,
                to: new_url,
            });
            apply.run(Command::Batch {
                commands: vec![set_field, Command::SetRedirects { redirects }],
            });
        });
    };
    let row = move |f: CmsField| {
        let key = StoredValue::new(f.name.clone());
        let value = Signal::derive(move || {
            entry.with(|e| {
                e.as_ref()
                    .and_then(|e| e.data.get(key.get_value()).cloned())
            })
        });
        // Valeur absente du schéma : avertissement (Pages CMS la retirerait) et ajout au schéma.
        let undeclared = col.with_untracked(|c| {
            c.as_ref()
                .is_some_and(|c| !c.fields.iter().any(|x| x.name == f.name))
        });
        let aside = undeclared.then(|| {
            let (schema, merge) = col.with_untracked(|c| {
                c.as_ref()
                    .map_or((false, true), |c| (c.schema.is_some(), c.merge))
            });
            let valid = !f.name.is_empty()
                && f.name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
            view! {
                {(schema && !merge).then(|| view! {
                    <span class="cms-warn" title=ui.t("cms-undeclared")>{icons::warning()}</span>
                })}
                <button type="button" class="icon-btn icon-btn--small cms-declare" disabled=!valid
                    title=move || if valid { ui.tx("cms-undeclared-add", &[]) } else { ui.tx("cms-undeclared-name", &[]) }
                    aria-label=ui.t("cms-undeclared-add")
                    on:click=move |_| apply.run(Command::AddCmsField {
                        folder: folder(),
                        def: serde_json::json!({ "name": key.get_value() }),
                        index: None,
                    })>{icons::plus()}</button>
            }
            .into_any()
        });
        // Épingle des colonnes : champs du schéma montrés dans la fiche (pas les valeurs hors schéma).
        let pins = (!undeclared)
            .then(use_context::<cmsfields::ColumnPins>)
            .flatten();
        // Date d'un contenu de flux corrigée à la main (D-186) : libellé marqué, retour à la date du
        // flux, date du flux rappelée sous le champ. Elle est gardée aux actualisations.
        let from_feed = entry.with_untracked(|e| {
            e.as_ref()
                .is_some_and(|e| e.data.get("feed_date").is_some())
        });
        if f.name == "date" && from_feed {
            let feed = Signal::derive(move || {
                entry.with(|e| {
                    e.as_ref()
                        .and_then(|e| e.data.get("feed_date"))
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
            });
            let day = |s: &str| s.get(..10).unwrap_or(s).to_string();
            let edited = Signal::derive(move || {
                let cur = value.get().and_then(|v| v.as_str().map(day));
                feed.get()
                    .is_some_and(|f| cur.is_some_and(|c| c != day(&f)))
            });
            let back = view! {
                {aside}
                <Show when=move || edited.get()>
                    <button type="button" class="icon-btn icon-btn--small cms-feed-reset"
                        title=ui.t("cms-feed-date-reset") aria-label=ui.t("cms-feed-date-reset")
                        on:click=move |_| if let Some(f) = feed.get_untracked() { set(key.get_value(), Some(Value::String(f))) }>{icons::reset()}</button>
                </Show>
            }
            .into_any();
            let line = cmsfields::field_row_pinned(
                f,
                value,
                Callback::new(move |v| set(key.get_value(), v)),
                cols,
                Some(back),
                pins,
            );
            return view! {
                <div class="cms-date-edit" class:is-edited=move || edited.get()>
                    {line}
                    <Show when=move || edited.get()>
                        <span class="cms-feed-note" title=ui.t("cms-feed-date-help")>
                            {icons::rss()}
                            {move || ui.tx("cms-feed-date", &[("date", feed.get().map(|f| crate::fmt_day(&ui.settings.with(|s| s.lang.clone()), &f)).unwrap_or_default())])}
                        </span>
                    </Show>
                </div>
            }
            .into_any();
        }
        cmsfields::field_row_pinned(
            f,
            value,
            Callback::new(move |v| set(key.get_value(), v)),
            cols,
            aside,
            pins,
        )
    };
    let heading = move || {
        entry
            .with(|e| e.as_ref().map(|e| entry_title(e, &title.get())))
            .unwrap_or_default()
    };
    let more_count = more.len();
    view! {
        <aside class="cms-item" aria-label=ui.t("cms-entry") data-entry=file.get_value()>
            <header class="cms-item-head">
                <h2>{heading}</h2>
                {move || entry.with(|e| e.as_ref().is_some_and(is_draft)).then(|| view! {
                    <span class="chip chip--archived" title=ui.t("cms-archived-help")>{ui.t("cms-archived")}</span>
                })}
                <button class="icon-btn" title=ui.t("action-close") aria-label=ui.t("action-close")
                    on:click=move |_| close.run(())>{icons::close()}</button>
            </header>
            <div class="cms-item-body">
                {move || auto.get().then(|| view! {
                    <div class="cms-auto" role="note">
                        <span class="cms-auto-icon">{icons::sparkle()}</span>
                        <span title=ui.t("locales-review-help")>{ui.t("cms-auto")}</span>
                        <button type="button" class="btn btn--small" on:click=move |_| review.run(file.get_value())>
                            {icons::check()}{ui.t("locales-review-ok")}
                        </button>
                    </div>
                })}
                {shown.into_iter().filter(|f| f.name != "body").map(row).collect_view()}
                <div class="cms-item-field" data-field="--body">
                    <span class="label">{body_label.clone().unwrap_or_else(|| ui.now("cms-body", &[]))}</span>
                    {
                        let body_text = Signal::derive(move || entry.with(|e| e.as_ref().map(|e| e.body.clone()).unwrap_or_default()));
                        let format = if crate::richtext::looks_like_html(&body_text.get_untracked()) {
                            crate::richtext::Format::Html
                        } else {
                            crate::richtext::Format::Markdown
                        };
                        view! {
                            <crate::richtext::RichText value=body_text format=format placeholder=ui.now("cms-body-empty", &[])
                                on_commit=Callback::new(move |body: String| {
                                    if entry.with_untracked(|x| x.as_ref().is_some_and(|x| x.body.trim_end() == body.trim_end())) {
                                        return;
                                    }
                                    apply.run(Command::SetEntryBody { folder: folder(), file: file.get_value(), body });
                                })/>
                        }
                    }
                </div>
                {(more_count > 0).then(|| view! {
                    <details class="cms-more">
                        <summary title=ui.t("cms-more-help")>
                            {icons::chevron_right()}
                            <span>{ui.tx("cms-more", &[("count", more_count.to_string())])}</span>
                        </summary>
                        <div class="cms-more-body">{more.into_iter().map(row).collect_view()}</div>
                    </details>
                })}
            </div>
            <footer class="cms-item-foot">
                <span class="muted path cms-item-file" title=move || format!("{}/{}.md", folder(), file.get_value())>
                    {move || format!("{}.md", file.get_value())}
                </span>
                {move || entry.get().map(|e| if is_draft(&e) {
                    let cmd = archive_command(folder(), &e, false);
                    view! {
                        <button class="btn" data-action="unarchive" title=ui.t("cms-unarchive-help")
                            on:click=move |_| apply.run(cmd.clone())>{icons::unarchive()}{ui.t("cms-unarchive")}</button>
                    }.into_any()
                } else {
                    let cmd = archive_command(folder(), &e, true);
                    view! {
                        <button class="icon-btn" data-action="archive" title=ui.t("cms-archive-help") aria-label=ui.t("cms-archive")
                            on:click=move |_| apply.run(cmd.clone())>{icons::archive()}</button>
                    }.into_any()
                })}
                <button class="icon-btn" data-action="delete" title=ui.t("action-delete") aria-label=ui.t("action-delete")
                    on:click=move |_| delete.run((folder(), file.get_value(), heading()))>{icons::trash()}</button>
                {move || entry.get().and_then(|e| e.url).map(|u| view! {
                    <button class="btn btn--primary" on:click=move |_| goto.run(u.clone())>{ui.t("cms-open-page")}</button>
                })}
            </footer>
        </aside>
    }
}
