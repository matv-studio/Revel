//! Champs de la fiche d'un contenu (étape 3.3). Le contrôle de chaque champ vient du schéma de
//! Pages CMS (`.pages.yml`) : texte, texte long, code, texte riche, image, date (avec heure et
//! format d'écriture), case à cocher, nombre, liste, choix, référence vers une autre
//! collection, objet (sous-fiche). Sans schéma, il est déduit de la valeur. Une valeur refusée
//! (champ obligatoire vide, motif non respecté) n'est pas écrite et le champ le signale.

use crate::richtext::{Format, RichText, looks_like_html};
use crate::site::capitalize;
use crate::{Ui, icons};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use revel_protocol::{CmsCollection, CmsField};
use serde_json::Value;
use wasm_bindgen::JsCast;

/// Collections du site (choix des références).
pub type Cols = Signal<Option<Vec<CmsCollection>>>;

/// Libellé d'un champ : celui du schéma, sinon le nom mis en forme (`date_debut` -> « Date debut »).
pub fn label_of(f: &CmsField) -> String {
    f.label
        .clone()
        .unwrap_or_else(|| capitalize(&f.name.replace(['_', '-'], " ")))
}

/// Type de contrôle d'un champ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Text,
    LongText,
    Code,
    Rich,
    Image,
    Date,
    Bool,
    Number,
    /// Liste de textes (pastilles).
    List,
    /// Liste de nombres ou de dates (D-139) : une ligne par valeur, réordonnable.
    ValueList {
        date: bool,
    },
    /// Liste d'images ou de fichiers (galerie) : vignettes, ajout par le choix des médias,
    /// retrait, ordre au glisser.
    Gallery {
        images: bool,
    },
    Select {
        multiple: bool,
    },
    Reference {
        multiple: bool,
    },
    Object,
    /// Liste d'objets (groupe de champs répété) : une carte par élément.
    ObjectList,
    /// Blocs de Pages CMS : liste d'éléments dont le type (`blockKey`) choisit les champs.
    Blocks,
    /// Valeur structurée sans contrôle dédié : texte JSON.
    Json,
    /// Couleur (`#rrggbb`) : pastille et valeur (D-212).
    Color,
    /// Lien : adresse, texte, nouvel onglet (D-212).
    Link,
}

fn multiple(f: &CmsField) -> bool {
    match f.options.get("multiple") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Object(_)) => true,
        _ => false,
    }
}

fn all_strings(v: Option<&Value>) -> bool {
    v.is_none_or(|v| v.is_null() || v.as_array().is_some_and(|a| a.iter().all(Value::is_string)))
}

/// Contrôle d'un champ : d'après son type, sinon d'après sa valeur.
pub fn kind_of(f: &CmsField, v: Option<&Value>) -> Kind {
    let Some(t) = f.kind.as_deref() else {
        return infer(v);
    };
    let many = f.list || (matches!(t, "image" | "file") && multiple(f));
    // Couleur et lien de Revel, écrits avec les types de Pages CMS (D-212).
    match crate::cmsschema::display_type(f).as_str() {
        "color" if v.is_none_or(|v| v.is_string() || v.is_null()) => return Kind::Color,
        "link" if v.is_none_or(|v| v.is_object() || v.is_null()) => return Kind::Link,
        _ => {}
    }
    match t {
        "select" => Kind::Select {
            multiple: multiple(f),
        },
        "reference" => Kind::Reference {
            multiple: multiple(f),
        },
        "image" | "file" if many && all_strings(v) => Kind::Gallery {
            images: t == "image",
        },
        "number" | "date" if many && v.is_none_or(|v| v.is_null() || v.is_array()) => {
            Kind::ValueList { date: t == "date" }
        }
        "string" | "text" | "image" | "file" | "list" if many || t == "list" => {
            if all_strings(v) {
                Kind::List
            } else {
                Kind::Json
            }
        }
        "object"
            if many && !f.fields.is_empty() && v.is_none_or(|v| v.is_array() || v.is_null()) =>
        {
            Kind::ObjectList
        }
        "block"
            if !f.fields.is_empty()
                && v.is_none_or(|v| v.is_array() || v.is_object() || v.is_null()) =>
        {
            Kind::Blocks
        }
        _ if many => Kind::Json,
        "string" | "uuid" => Kind::Text,
        "text" => Kind::LongText,
        "code" => Kind::Code,
        "rich_text" => Kind::Rich,
        "image" | "file" => Kind::Image,
        "date" => Kind::Date,
        "boolean" => Kind::Bool,
        "number" => Kind::Number,
        "object" if !f.fields.is_empty() && v.is_none_or(|v| v.is_object() || v.is_null()) => {
            Kind::Object
        }
        "object" | "block" => Kind::Json,
        _ => infer(v),
    }
}

fn infer(v: Option<&Value>) -> Kind {
    match v {
        Some(Value::Bool(_)) => Kind::Bool,
        Some(Value::Number(_)) => Kind::Number,
        Some(Value::Array(a))
            if !a.is_empty() && a.iter().all(|x| x.as_str().is_some_and(is_image)) =>
        {
            Kind::Gallery { images: true }
        }
        Some(Value::Array(a)) if !a.is_empty() && a.iter().all(Value::is_number) => {
            Kind::ValueList { date: false }
        }
        Some(Value::Array(a))
            if !a.is_empty() && a.iter().all(|x| x.as_str().is_some_and(is_date)) =>
        {
            Kind::ValueList { date: true }
        }
        Some(Value::Array(a)) if a.iter().all(Value::is_string) => Kind::List,
        // Liste d'objets sans schéma (crédits d'un site importé…) : cartes, champs déduits.
        Some(Value::Array(a)) if !a.is_empty() && a.iter().all(Value::is_object) => {
            Kind::ObjectList
        }
        Some(Value::Array(_) | Value::Object(_)) => Kind::Json,
        Some(Value::String(s)) if is_date(s) => Kind::Date,
        Some(Value::String(s)) if is_image(s) => Kind::Image,
        Some(Value::String(s)) if looks_like_html(s) => Kind::Rich,
        Some(Value::String(s)) if s.contains('\n') || s.chars().count() > 90 => Kind::LongText,
        _ => Kind::Text,
    }
}

/// Texte commençant par une date ISO (`2024-05-01…`).
pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 10
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[7] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
}

pub(crate) fn is_image(s: &str) -> bool {
    let l = s.to_lowercase();
    [".jpg", ".jpeg", ".png", ".webp", ".avif", ".gif", ".svg"]
        .iter()
        .any(|e| l.ends_with(e))
}

/// Valeur simple en texte (`null` : vide).
pub fn scalar(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        v => v.to_string(),
    }
}

/// Nom de fichier tiré d'un texte (`L'Été à Oka` -> `l-ete-a-oka`).
pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().to_lowercase().chars() {
        let c = match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'œ' => {
                out.push('o');
                'e'
            }
            'æ' => {
                out.push('a');
                'e'
            }
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        };
        if c != '-' || !out.ends_with('-') {
            out.push(c);
        }
    }
    let out = out.trim_matches('-').chars().take(80).collect::<String>();
    if out.is_empty() {
        "contenu".into()
    } else {
        out
    }
}

// ------------------------------------------------------------------ Dates

/// Date et heure, sans fuseau (comme les champs de saisie).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Parts {
    y: i32,
    mo: u32,
    d: u32,
    h: u32,
    mi: u32,
    s: u32,
}

/// Élément d'un format de date-fns (`yyyy-MM-dd'T'HH:mm:ss`, celui de Pages CMS).
enum Tok {
    Num(char, usize),
    Lit(String),
}

fn tokens(fmt: &str) -> Vec<Tok> {
    let cs: Vec<char> = fmt.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '\'' {
            // Texte entre apostrophes ; « '' » : une apostrophe.
            let mut lit = String::new();
            i += 1;
            while i < cs.len() {
                if cs[i] == '\'' {
                    if cs.get(i + 1) == Some(&'\'') {
                        lit.push('\'');
                        i += 2;
                        continue;
                    }
                    break;
                }
                lit.push(cs[i]);
                i += 1;
            }
            i += 1;
            if lit.is_empty() {
                lit.push('\'');
            }
            out.push(Tok::Lit(lit));
        } else if "yMdHms".contains(c) {
            let start = i;
            while i < cs.len() && cs[i] == c {
                i += 1;
            }
            out.push(Tok::Num(c, i - start));
        } else {
            out.push(Tok::Lit(c.to_string()));
            i += 1;
        }
    }
    out
}

fn parse_date(fmt: &str, s: &str) -> Option<Parts> {
    let mut p = Parts {
        y: 1970,
        mo: 1,
        d: 1,
        h: 0,
        mi: 0,
        s: 0,
    };
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    for t in tokens(fmt) {
        match t {
            Tok::Lit(l) => {
                for c in l.chars() {
                    if b.get(i) != Some(&c) {
                        return None;
                    }
                    i += 1;
                }
            }
            Tok::Num(c, n) => {
                let (min, max) = match (c, n) {
                    ('y', 2) => (2, 2),
                    ('y', _) => (4, 4),
                    (_, 1) => (1, 2),
                    (_, n) => (n, n),
                };
                let start = i;
                while i < b.len() && i - start < max && b[i].is_ascii_digit() {
                    i += 1;
                }
                if i - start < min {
                    return None;
                }
                let v: u32 = b[start..i].iter().collect::<String>().parse().ok()?;
                match c {
                    'y' if n == 2 => p.y = 2000 + v as i32,
                    'y' => p.y = v as i32,
                    'M' => p.mo = v,
                    'd' => p.d = v,
                    'H' => p.h = v,
                    'm' => p.mi = v,
                    _ => p.s = v,
                }
            }
        }
    }
    (i == b.len()
        && (1..=12).contains(&p.mo)
        && (1..=31).contains(&p.d)
        && p.h < 24
        && p.mi < 60
        && p.s < 61)
        .then_some(p)
}

fn format_date(fmt: &str, p: Parts) -> String {
    tokens(fmt)
        .into_iter()
        .map(|t| match t {
            Tok::Lit(l) => l,
            Tok::Num(c, n) => {
                let (v, w) = match c {
                    'y' if n == 2 => (p.y.rem_euclid(100) as u32, 2),
                    'y' => (p.y.max(0) as u32, n),
                    'M' => (p.mo, n.min(2)),
                    'd' => (p.d, n.min(2)),
                    'H' => (p.h, n.min(2)),
                    'm' => (p.mi, n.min(2)),
                    _ => (p.s, n.min(2)),
                };
                format!("{v:0w$}")
            }
        })
        .collect()
}

/// Date ISO, avec ou sans heure (`2024-05-01`, `2024-05-01T10:30`, `2024-05-01 10:30:00Z`).
fn iso_parts(v: &str) -> Option<Parts> {
    let v = v.trim();
    let v = if v.as_bytes().get(10) == Some(&b' ') {
        format!("{}T{}", &v[..10], &v[11..])
    } else {
        v.to_string()
    };
    [
        ("yyyy-MM-dd'T'HH:mm:ss", 19),
        ("yyyy-MM-dd'T'HH:mm", 16),
        ("yyyy-MM-dd", 10),
    ]
    .into_iter()
    .find_map(|(fmt, len)| v.get(..len).and_then(|s| parse_date(fmt, s)))
}

fn time_of(f: &CmsField) -> bool {
    f.options.get("time").and_then(Value::as_bool) == Some(true)
}

fn input_format(time: bool) -> &'static str {
    if time {
        "yyyy-MM-dd'T'HH:mm"
    } else {
        "yyyy-MM-dd"
    }
}

/// Format d'écriture d'une date (`options.format` de Pages CMS, sinon celui du champ de saisie).
fn save_format(f: &CmsField) -> String {
    f.options
        .get("format")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| input_format(time_of(f)).into())
}

/// Valeur enregistrée -> valeur du champ de saisie (`date` ou `datetime-local`).
pub fn date_read(f: &CmsField, v: &str) -> String {
    parse_date(&save_format(f), v.trim())
        .or_else(|| iso_parts(v))
        .map(|p| format_date(input_format(time_of(f)), p))
        .unwrap_or_default()
}

/// Valeur du champ de saisie -> valeur enregistrée, au format du schéma.
pub fn date_write(f: &CmsField, input: &str) -> String {
    iso_parts(input)
        .map(|p| format_date(&save_format(f), p))
        .unwrap_or_default()
}

/// Date du jour au format du champ (valeur d'un nouveau contenu, comme Pages CMS).
pub fn date_now(f: &CmsField) -> String {
    let d = js_sys::Date::new_0();
    let p = Parts {
        y: d.get_full_year() as i32,
        mo: d.get_month() + 1,
        d: d.get_date(),
        h: d.get_hours(),
        mi: d.get_minutes(),
        s: d.get_seconds(),
    };
    format_date(&save_format(f), p)
}

// ------------------------------------------------------------------ Choix et références

/// Choix d'un champ `select` : (valeur, libellé).
pub fn choices(f: &CmsField) -> Vec<(String, String)> {
    f.options
        .get("values")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| match x {
                    Value::Object(o) => {
                        let v = scalar(o.get("value").or(o.get("name"))?);
                        let l = o.get("label").map(scalar).unwrap_or_else(|| v.clone());
                        Some((v, l))
                    }
                    Value::Null => None,
                    x => Some((scalar(x), scalar(x))),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn access<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |acc, k| acc.get(k))
}

/// Modèle de Pages CMS (`{fields.title}`, `{name}`, `{path}`) rempli avec un contenu ; un nom
/// sans `fields.` est aussi cherché parmi les champs.
pub fn interpolate(tpl: &str, item: &Value) -> String {
    let mut out = String::new();
    let mut rest = tpl;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('}') else {
            out.push_str(&rest[i..]);
            return out;
        };
        let token = rest[i + 1..i + j].trim();
        let v = access(item, token).or_else(|| access(item, &format!("fields.{token}")));
        out.push_str(&v.map(scalar).unwrap_or_default());
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out
}

/// Contenus proposés par un champ `reference` : (valeur écrite, libellé), triés par libellé.
pub fn reference_choices(cols: &[CmsCollection], f: &CmsField) -> Vec<(String, String)> {
    let Some(name) = f.options.get("collection").and_then(Value::as_str) else {
        return Vec::new();
    };
    let Some(c) = cols
        .iter()
        .find(|c| c.schema.as_deref() == Some(name))
        .or_else(|| cols.iter().find(|c| c.id == name))
    else {
        return Vec::new();
    };
    let vt = f
        .options
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("{path}");
    let lt = f
        .options
        .get("label")
        .and_then(Value::as_str)
        .unwrap_or("{name}");
    let mut out: Vec<(String, String)> = c
        .entries
        .iter()
        .map(|e| {
            let item = serde_json::json!({
                "name": format!("{}.md", e.file),
                "path": format!("{}/{}.md", c.folder, e.file),
                "fields": e.data,
            });
            let v = interpolate(vt, &item);
            let l = interpolate(lt, &item);
            let l = if l.trim().is_empty() { v.clone() } else { l };
            (v, l)
        })
        .filter(|(v, _)| !v.is_empty())
        .collect();
    out.sort_by_key(|(_, l)| l.to_lowercase());
    out
}

/// Nom du fichier d'un nouveau contenu d'après le modèle de la collection
/// (`{fields.slug}.md`, `{year}-{month}-{day}-{primary}.md`) ; `None` s'il est inutilisable
/// (vide, dans un sous-dossier).
pub fn file_from_template(tpl: &str, primary: &str, data: &Value) -> Option<String> {
    let d = js_sys::Date::new_0();
    let pad = |n: u32| format!("{n:02}");
    let t = tpl
        .replace("{year}", &d.get_full_year().to_string())
        .replace("{month}", &pad(d.get_month() + 1))
        .replace("{day}", &pad(d.get_date()))
        .replace("{hour}", &pad(d.get_hours()))
        .replace("{minute}", &pad(d.get_minutes()))
        .replace("{second}", &pad(d.get_seconds()))
        .replace("{primary}", &format!("{{fields.{primary}}}"))
        .replace("{slug}", &format!("{{fields.{primary}}}"));
    let mut out = String::new();
    let mut rest = t.as_str();
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let j = rest[i..].find('}')?;
        let token = rest[i + 1..i + j].trim().trim_start_matches("fields.");
        let v = access(data, token).map(scalar).unwrap_or_default();
        if !v.trim().is_empty() {
            out.push_str(&slugify(&v));
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    let stem = out
        .strip_suffix(".md")
        .or_else(|| out.strip_suffix(".markdown"))
        .unwrap_or(&out)
        .trim_matches('-');
    (!stem.is_empty() && !stem.contains(['/', '\\'])).then(|| stem.to_string())
}

// ------------------------------------------------------------------ Validation

fn is_empty(v: &Option<Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(Value::Array(a)) => a.is_empty(),
        _ => false,
    }
}

/// Motif d'un champ (expression régulière JavaScript, comme Pages CMS) ; motif illisible :
/// accepté.
fn matches_pattern(pattern: &str, s: &str) -> bool {
    let Some(ctor) = js_sys::Reflect::get(&js_sys::global(), &"RegExp".into())
        .ok()
        .and_then(|c| c.dyn_into::<js_sys::Function>().ok())
    else {
        return true;
    };
    match js_sys::Reflect::construct(&ctor, &js_sys::Array::of1(&pattern.into())) {
        Ok(r) => r.unchecked_into::<js_sys::RegExp>().test(s),
        Err(_) => true,
    }
}

/// Raison du refus d'une valeur, sinon `None`.
pub fn problem(ui: Ui, f: &CmsField, v: &Option<Value>) -> Option<String> {
    if f.required && is_empty(v) {
        return Some(ui.now("cms-required", &[]));
    }
    if let (Some(p), Some(Value::String(s))) = (&f.pattern, v)
        && !s.is_empty()
        && !matches_pattern(p, s)
    {
        // Message du schéma s'il y en a un (Pages CMS : `pattern: { regex, message }`).
        return Some(
            f.pattern_message
                .clone()
                .unwrap_or_else(|| ui.now("cms-pattern", &[])),
        );
    }
    None
}

// ------------------------------------------------------------------ Fiche

/// Ligne de la fiche : libellé (aide au survol, marque d'un champ obligatoire), contrôle,
/// message d'erreur. `set` reçoit la nouvelle valeur (`None` : champ retiré) ; un objet affiche
/// ses champs dans un cadre.
/// Colonnes du tableau d'une collection, réglées depuis la fiche : épingle à côté de chaque champ
/// (montré en colonne ou non).
#[derive(Clone, Copy)]
pub struct ColumnPins {
    /// Champs montrés en colonnes.
    pub shown: Signal<Vec<String>>,
    /// Montre ou retire un champ des colonnes.
    pub toggle: Callback<String>,
}

/// Épingle d'un champ : montré ou non en colonne du tableau.
fn pin_button(ui: Ui, pins: ColumnPins, name: String) -> AnyView {
    let n = StoredValue::new(name);
    let on = move || pins.shown.with(|s| n.with_value(|n| s.contains(n)));
    view! {
        <button type="button" class="icon-btn icon-btn--small cms-pin" class:is-on=on
            aria-pressed=move || on().to_string()
            title=move || ui.now(if on() { "cms-pin-off" } else { "cms-pin-on" }, &[])
            aria-label=move || ui.now(if on() { "cms-pin-off" } else { "cms-pin-on" }, &[])
            on:click=move |e| { e.prevent_default(); e.stop_propagation(); pins.toggle.run(n.get_value()) }>
            {move || if on() { icons::pin_filled() } else { icons::pin() }}
        </button>
    }
    .into_any()
}

pub fn field_row(
    f: CmsField,
    value: Signal<Option<Value>>,
    set: Callback<Option<Value>>,
    cols: Cols,
    aside: Option<AnyView>,
) -> AnyView {
    field_row_pinned(f, value, set, cols, aside, None)
}

/// Ligne d'un champ, avec l'épingle des colonnes (champs de premier niveau de la fiche).
pub fn field_row_pinned(
    f: CmsField,
    value: Signal<Option<Value>>,
    set: Callback<Option<Value>>,
    cols: Cols,
    aside: Option<AnyView>,
    pins: Option<ColumnPins>,
) -> AnyView {
    let ui = expect_context::<Ui>();
    let pin = pins.map(|p| pin_button(ui, p, f.name.clone()));
    let aside = match (aside, pin) {
        (Some(a), Some(p)) => Some(view! { {a}{p} }.into_any()),
        (a, p) => a.or(p),
    };
    let kind = kind_of(&f, value.get_untracked().as_ref());
    let label = label_of(&f);
    let help = f.description.clone();
    let name = f.name.clone();
    let head = view! {
        <span class="label cms-label" title=help.clone().unwrap_or_else(|| f.name.clone())>
            <span class="cms-label-text">{label}</span>
            {f.required.then(|| view! { <span class="cms-req" title=ui.t("cms-required-mark")>"*"</span> })}
            {help.is_some().then(icons::info)}
        </span>
    };
    if matches!(kind, Kind::ObjectList | Kind::Blocks) {
        let mut f = f;
        // Sans schéma : champs déduits des clés des éléments (dans l'ordre où ils apparaissent).
        if kind == Kind::ObjectList
            && f.fields.is_empty()
            && let Some(Value::Array(a)) = value.get_untracked()
        {
            for o in a.iter().filter_map(Value::as_object) {
                for k in o.keys() {
                    if !f.fields.iter().any(|x| &x.name == k) {
                        f.fields.push(CmsField {
                            name: k.clone(),
                            ..Default::default()
                        });
                    }
                }
            }
        }
        return repeat_view(ui, f, kind, value, set, cols, head.into_any());
    }
    if kind == Kind::Object {
        let subs = f.fields.clone();
        return view! {
            <fieldset class="cms-object" data-field=name>
                <legend>{head}</legend>
                {subs.into_iter().filter(|s| !s.hidden).map(|s| {
                    let key = StoredValue::new(s.name.clone());
                    let sub_value = Signal::derive(move || value.get().and_then(|o| o.get(key.get_value()).cloned()));
                    let sub_set = Callback::new(move |v: Option<Value>| {
                        let mut o = value.get_untracked().and_then(|x| x.as_object().cloned()).unwrap_or_default();
                        match v {
                            Some(v) => { o.insert(key.get_value(), v); }
                            None => { o.remove(&key.get_value()); }
                        }
                        set.run(Some(Value::Object(o)));
                    });
                    field_row(s, sub_value, sub_set, cols, None)
                }).collect_view()}
            </fieldset>
        }
        .into_any();
    }
    let error = RwSignal::new(None::<String>);
    let fs = StoredValue::new(f);
    let commit = Callback::new(move |v: Option<Value>| {
        if let Some(m) = fs.with_value(|f| problem(ui, f, &v)) {
            error.set(Some(m));
            return;
        }
        error.set(None);
        set.run(v);
    });
    let control = control(kind, fs, value, commit, cols, error);
    let inline = kind == Kind::Bool;
    let err = move || {
        error
            .get()
            .map(|m| view! { <span class="field-error" role="alert">{m}</span> })
    };
    // Contrôle composé (texte riche, pastilles) : pas dans un `<label>`, qui renverrait chaque
    // clic vers son premier bouton.
    let composite = aside.is_some()
        || matches!(
            kind,
            Kind::Rich
                | Kind::List
                | Kind::Gallery { .. }
                | Kind::Image
                | Kind::Select { multiple: true }
                | Kind::Reference { multiple: true }
                | Kind::ValueList { .. }
                | Kind::Color
                | Kind::Link
        );
    // Actions à droite du libellé (valeur hors schéma : avertissement, ajout au schéma).
    let head = match aside {
        Some(a) => view! { <div class="cms-field-head">{head}{a}</div> }.into_any(),
        None => head.into_any(),
    };
    if composite {
        view! {
            <div class="cms-item-field" class:is-inline=inline class:is-invalid=move || error.with(Option::is_some) data-field=name>
                {head}{control}{err}
            </div>
        }
        .into_any()
    } else {
        view! {
            <label class="cms-item-field" class:is-inline=inline class:is-invalid=move || error.with(Option::is_some) data-field=name>
                {head}{control}{err}
            </label>
        }
        .into_any()
    }
}

fn control(
    kind: Kind,
    f: StoredValue<CmsField>,
    value: Signal<Option<Value>>,
    commit: Callback<Option<Value>>,
    cols: Cols,
    error: RwSignal<Option<String>>,
) -> AnyView {
    let ui = expect_context::<Ui>();
    let text = move || match value.get() {
        Some(Value::String(s)) => s,
        Some(Value::Number(n)) => n.to_string(),
        Some(v @ (Value::Array(_) | Value::Object(_))) => {
            serde_json::to_string_pretty(&v).unwrap_or_default()
        }
        _ => String::new(),
    };
    let commit_text = move |v: String| commit.run(Some(Value::String(v)));
    let strings = move || -> Vec<String> {
        match value.get() {
            Some(Value::Array(a)) => a.iter().map(scalar).filter(|s| !s.is_empty()).collect(),
            Some(Value::String(s)) if !s.is_empty() => vec![s],
            _ => Vec::new(),
        }
    };
    let write_strings = move |v: Vec<String>| {
        commit.run(Some(Value::Array(
            v.into_iter().map(Value::String).collect(),
        )))
    };
    // Marqueur de publication (`published`, `draft`) : état montré, changé par « Archive » /
    // « Unarchive » (D-203, demande du 25/11 : un seul outil).
    let marker = f.with_value(|f| f.name.clone());
    if kind == Kind::Bool && matches!(marker.as_str(), "published" | "draft") {
        let draft = marker == "draft";
        return view! {
            {move || {
                let archived = match value.get() {
                    Some(Value::Bool(b)) => b == draft,
                    _ => false,
                };
                if archived {
                    view! { <span class="chip chip--archived cms-state" data-state="archived">{ui.t("cms-archived")}</span> }.into_any()
                } else {
                    view! { <span class="chip chip--ok cms-state" data-state="published">{ui.t("cms-published")}</span> }.into_any()
                }
            }}
        }
        .into_any();
    }
    match kind {
        Kind::Color => {
            let hex = move || match value.get() {
                Some(Value::String(s)) => s,
                _ => String::new(),
            };
            // Pastille : sélecteur de couleur du système (couleur sans transparence).
            let six = move || {
                let h = hex();
                let h = h.trim_start_matches('#');
                match h.len() {
                    3 => h.chars().flat_map(|c| [c, c]).collect::<String>(),
                    6 | 8 => h[..6].to_string(),
                    _ => "000000".into(),
                }
            };
            view! {
                <div class="cms-color" data-kind="color">
                    <label class="cms-color-swatch" style=move || format!("background: {}", if hex().is_empty() { "transparent".into() } else { hex() })
                        title=ui.t("color-open")>
                        <input type="color" aria-label=ui.t("color-open") prop:value=move || format!("#{}", six())
                            on:change=move |e| commit.run(Some(Value::String(event_target_value(&e).to_uppercase())))/>
                    </label>
                    <input class="input input--mono" type="text" spellcheck="false" placeholder="#RRGGBB" prop:value=hex
                        on:change=move |e| {
                            let mut v = event_target_value(&e).trim().to_string();
                            if !v.is_empty() && !v.starts_with('#') { v.insert(0, '#'); }
                            commit.run(if v.is_empty() { None } else { Some(Value::String(v.to_uppercase())) })
                        }/>
                </div>
            }
            .into_any()
        }
        Kind::Link => {
            let part = move |k: &str| value.with(|v| v.as_ref().and_then(|v| v.get(k)).cloned());
            let write = move |k: &'static str, x: Value| {
                let mut o = match value.get_untracked() {
                    Some(Value::Object(o)) => o,
                    _ => serde_json::Map::new(),
                };
                if x.is_null() || x == Value::String(String::new()) || x == Value::Bool(false) {
                    o.remove(k);
                } else {
                    o.insert(k.into(), x);
                }
                commit.run(if o.is_empty() { None } else { Some(Value::Object(o)) });
            };
            let s = move |k: &str| part(k).and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
            view! {
                <div class="cms-link" data-kind="link">
                    <input class="input input--mono" type="text" spellcheck="false" placeholder="https://" data-part="url"
                        aria-label=ui.t("cms-link-url") prop:value=move || s("url")
                        on:change=move |e| write("url", Value::String(event_target_value(&e).trim().to_string()))/>
                    <input class="input" type="text" data-part="text" placeholder=ui.t("cms-link-text")
                        aria-label=ui.t("cms-link-text") prop:value=move || s("text")
                        on:change=move |e| write("text", Value::String(event_target_value(&e).trim().to_string()))/>
                    <label class="view-line cms-link-tab">
                        <span>{ui.t("cms-link-new-tab")}</span>
                        <span class="switch">
                            <input type="checkbox" data-part="new_tab" prop:checked=move || matches!(part("new_tab"), Some(Value::Bool(true)))
                                on:change=move |e| write("new_tab", Value::Bool(event_target_checked(&e)))/>
                            <span class="switch-track"></span>
                        </span>
                    </label>
                </div>
            }
            .into_any()
        }
        Kind::Bool => view! {
            <span class="switch">
                <input type="checkbox" prop:checked=move || matches!(value.get(), Some(Value::Bool(true)))
                    on:change=move |e| commit.run(Some(Value::Bool(event_target_checked(&e))))/>
                <span class="switch-track"></span>
            </span>
        }
        .into_any(),
        Kind::Number => {
            // Limites et pas du schéma (Pages CMS : `options.min`, `max`, `step`).
            let opt = |k: &str| f.with_value(|f| f.options.get(k).and_then(Value::as_f64)).map(|n| n.to_string());
            let (min, max, step) = (opt("min"), opt("max"), opt("step").unwrap_or_else(|| "any".into()));
            view! {
            <input class="input" type="number" step=step min=min max=max prop:value=text
                on:change=move |e| {
                    let v = event_target_value(&e);
                    let n = v.trim().parse::<f64>().ok().and_then(|x| {
                        if x.fract() == 0.0 && x.abs() < 1e15 { Some(serde_json::Number::from(x as i64)) } else { serde_json::Number::from_f64(x) }
                    });
                    commit.run(n.map(Value::Number).or(Some(Value::Null)));
                }/>
            }
            .into_any()
        }
        Kind::Date => {
            let time = f.with_value(time_of);
            let typed = f.with_value(|f| f.kind.is_some());
            view! {
                <input class="input" type=if time { "datetime-local" } else { "date" }
                    prop:value=move || f.with_value(|f| date_read(f, &text()))
                    on:change=move |e| {
                        let v = event_target_value(&e);
                        let out = if v.is_empty() {
                            v
                        } else if typed {
                            f.with_value(|f| date_write(f, &v))
                        } else {
                            // Sans schéma : l'heure éventuelle de l'ancienne valeur est gardée.
                            let old = text();
                            if old.len() > 10 && is_date(&old) { format!("{v}{}", &old[10..]) } else { v }
                        };
                        commit_text(out)
                    }/>
            }
            .into_any()
        }
        Kind::Rich => {
            let declared = f.with_value(|f| f.options.get("format").and_then(Value::as_str).map(str::to_lowercase));
            let t = text();
            let format = match declared.as_deref() {
                Some("html") => Format::Html,
                Some("markdown") => Format::Markdown,
                _ if t.trim().is_empty() || looks_like_html(&t) => Format::Html,
                _ => Format::Markdown,
            };
            view! {
                <RichText value=Signal::derive(text) format=format
                    on_commit=Callback::new(move |v: String| commit_text(v))/>
            }
            .into_any()
        }
        Kind::LongText => view! {
            <textarea class="input cms-textarea" rows="4" prop:value=text
                on:change=move |e| commit_text(event_target_value(&e))></textarea>
        }
        .into_any(),
        Kind::Code => view! {
            <textarea class="input cms-textarea cms-json" rows="6" spellcheck="false" prop:value=text
                on:change=move |e| commit_text(event_target_value(&e))></textarea>
        }
        .into_any(),
        Kind::Json => view! {
            <textarea class="input cms-textarea cms-json" rows="5" spellcheck="false" prop:value=text
                on:change=move |e| {
                    let t = event_target_value(&e);
                    if t.trim().is_empty() {
                        return commit.run(None);
                    }
                    match serde_json::from_str::<Value>(&t) {
                        Ok(v) => commit.run(Some(v)),
                        Err(err) => error.set(Some(ui.now("cms-json", &[("detail", err.to_string())]))),
                    }
                }></textarea>
        }
        .into_any(),
        Kind::List => view! {
            <TagsInput items=Signal::derive(strings) set=Callback::new(write_strings)/>
        }
        .into_any(),
        Kind::ValueList { date } => {
            let items = Signal::derive(move || match value.get() {
                Some(Value::Array(a)) => a.iter().map(scalar).collect(),
                _ => Vec::new(),
            });
            let write = move |v: Vec<String>| {
                let list = v
                    .into_iter()
                    .filter(|x| !x.trim().is_empty())
                    .map(|x| {
                        if date {
                            Value::String(x)
                        } else {
                            x.trim()
                                .parse::<f64>()
                                .ok()
                                .and_then(|n| {
                                    if n.fract() == 0.0 && n.abs() < 1e15 {
                                        Some(serde_json::Number::from(n as i64))
                                    } else {
                                        serde_json::Number::from_f64(n)
                                    }
                                })
                                .map(Value::Number)
                                .unwrap_or(Value::String(x))
                        }
                    })
                    .collect();
                commit.run(Some(Value::Array(list)))
            };
            view! { <RowsEditor items=items set=Callback::new(write) input=if date { "date" } else { "number" }/> }.into_any()
        }
        Kind::Gallery { images } => {
            let max = f.with_value(|f| f.options.get("max").and_then(Value::as_u64)).map(|m| m as usize);
            view! {
                <Gallery items=Signal::derive(strings) set=Callback::new(write_strings) images=images max=max/>
            }
            .into_any()
        }
        Kind::Image => {
            // Fichier du site : vignette (clic : choisir, ✕ : retirer, fichier déposé : importé),
            // adresse modifiable à côté (adresse d'un autre site possible).
            let images = f.with_value(|f| f.kind.as_deref() != Some("file"));
            let base = crate::library::canvas_base(ui, &ui.site_path().unwrap_or_default());
            let thumb = move || {
                let t = text();
                let image = images || is_image(&t);
                (image && !t.trim().is_empty())
                    .then(|| base.get().map(|b| crate::library::thumb_src(&b, t.trim())))
                    .flatten()
            };
            let dropping = RwSignal::new(false);
            let import = move |fs: Vec<web_sys::File>| {
                let Some(p) = ui.site_path() else { return };
                let Some(f) = fs.into_iter().next() else { return };
                spawn_local(async move {
                    let Ok(bytes) = crate::files::read(&f).await else { return };
                    match crate::api::edit_import_media(&p, &f.name(), &bytes).await {
                        Ok(m) => {
                            ui.media_rev.update(|n| *n += 1);
                            commit_text(m.url);
                        }
                        Err(e) => ui.fail(e),
                    }
                });
            };
            view! {
                <span class="cms-media" class:is-dropping=move || dropping.get()
                    on:dragover=move |e: ev::DragEvent| if crate::files::has_files(&e) { e.prevent_default(); dropping.set(true) }
                    on:dragleave=move |_| dropping.set(false)
                    on:drop=move |e: ev::DragEvent| {
                        dropping.set(false);
                        if crate::files::has_files(&e) {
                            e.prevent_default();
                            import(crate::files::list(e.data_transfer().and_then(|dt| dt.files())));
                        }
                    }>
                    <span class="cms-gallery__item cms-media__tile">
                        <button type="button" class="cms-gallery__thumb"
                            title=move || { let t = text(); if t.is_empty() { ui.now(if images { "picker-choose-image" } else { "picker-choose-media" }, &[]) } else { format!("{t}\n{}", ui.now("cms-gallery-replace", &[])) } }
                            on:click=move |_| crate::library::pick_media(ui, images, None, commit_text)>
                            {move || match thumb() {
                                Some(src) => view! { <img src=src alt="" draggable="false"/> }.into_any(),
                                None => view! { <span class="cms-gallery__file">{if images { icons::image() } else { icons::file() }}<span>{move || { let t = text(); t.rsplit('/').next().unwrap_or("").to_string() }}</span></span> }.into_any(),
                            }}
                        </button>
                        {move || (!text().is_empty()).then(|| view! {
                            <button type="button" class="cms-gallery__remove" title=ui.t("cms-gallery-remove") aria-label=ui.t("cms-gallery-remove")
                                on:click=move |_| commit.run(None)>{icons::close()}</button>
                        })}
                    </span>
                    <input class="input cms-media__path" type="text" spellcheck="false" prop:value=text
                        placeholder=ui.t("cms-media-path")
                        on:change=move |e| commit_text(event_target_value(&e))/>
                </span>
            }
            .into_any()
        }
        // Adresse (lien de paiement, vidéo…) : vérifiée et ouvrable d'un clic.
        Kind::Text if text().starts_with("http://") || text().starts_with("https://") => view! {
            <span class="field-line">
                <input class="input" type="url" spellcheck="false" prop:value=text
                    on:change=move |e| commit_text(event_target_value(&e))/>
                <button type="button" class="icon-btn icon-btn--small" title=ui.t("siteinfo-open-link") aria-label=ui.t("siteinfo-open-link")
                    on:click=move |_| { let u = text(); spawn_local(async move { let _ = crate::api::open_external(&u).await; }); }>
                    {icons::external()}</button>
            </span>
        }
        .into_any(),
        Kind::Text => view! {
            <input class="input" type="text" spellcheck="true" prop:value=text
                on:change=move |e| commit_text(event_target_value(&e))/>
        }
        .into_any(),
        Kind::Select { multiple: false } => {
            let options = Signal::derive(move || f.with_value(choices));
            view! { <SelectOne options=options value=Signal::derive(text) set=Callback::new(commit_text)/> }.into_any()
        }
        Kind::Select { multiple: true } => {
            let options = f.with_value(choices);
            let max = f.with_value(|f| f.options.get("max").and_then(Value::as_u64)).map(|m| m as usize);
            view! {
                <div class="choice-chips" role="group">
                    {move || {
                        let on = strings();
                        let mut list = options.clone();
                        for v in &on {
                            if !list.iter().any(|(x, _)| x == v) {
                                list.push((v.clone(), v.clone()));
                            }
                        }
                        list.into_iter().map(|(v, l)| {
                            let is_on = on.contains(&v);
                            let full = !is_on && max.is_some_and(|m| on.len() >= m);
                            view! {
                                <button type="button" class="chip chip--choice" class:is-on=is_on
                                    aria-pressed=is_on.to_string() disabled=full
                                    on:click=move |_| {
                                        let mut cur = strings();
                                        if let Some(i) = cur.iter().position(|x| *x == v) { cur.remove(i); } else { cur.push(v.clone()); }
                                        write_strings(cur)
                                    }>{l}</button>
                            }
                        }).collect_view()
                    }}
                </div>
            }
            .into_any()
        }
        Kind::Reference { multiple: false } => {
            let options = Signal::derive(move || {
                cols.with(|c| f.with_value(|f| reference_choices(c.as_deref().unwrap_or_default(), f)))
            });
            view! { <SelectOne options=options value=Signal::derive(text) set=Callback::new(commit_text)/> }.into_any()
        }
        Kind::Reference { multiple: true } => {
            let options = Memo::new(move |_| {
                cols.with(|c| f.with_value(|f| reference_choices(c.as_deref().unwrap_or_default(), f)))
            });
            let max = f.with_value(|f| f.options.get("max").and_then(Value::as_u64)).map(|m| m as usize);
            let label = move |v: &str| {
                options.with(|o| o.iter().find(|(x, _)| x == v).map(|(_, l)| l.clone())).unwrap_or_else(|| v.to_string())
            };
            let dragging = RwSignal::new(None::<usize>);
            let move_item = move |from: usize, to: usize| {
                let mut cur = strings();
                if from < cur.len() && to < cur.len() && from != to {
                    let it = cur.remove(from);
                    cur.insert(to, it);
                    write_strings(cur);
                }
            };
            view! {
                <div class="tags-input cms-refs">
                    {move || strings().into_iter().enumerate().map(|(i, v)| view! {
                        <span class="chip chip--tag" data-value=v.clone() title=format!("{v}\n{}", ui.now("cms-ref-order-help", &[])) draggable="true" tabindex="0"
                            class:is-dragging=move || dragging.get() == Some(i)
                            on:dragstart=move |e: ev::DragEvent| { dragging.set(Some(i)); if let Some(dt) = e.data_transfer() { let _ = dt.set_data("text/plain", ""); } }
                            on:dragend=move |_| dragging.set(None)
                            on:dragover=move |e: ev::DragEvent| if dragging.get_untracked().is_some() { e.prevent_default() }
                            on:drop=move |e: ev::DragEvent| if let Some(from) = dragging.get_untracked() { e.prevent_default(); dragging.set(None); move_item(from, i) }
                            on:keydown=move |e: ev::KeyboardEvent| {
                                if !e.alt_key() { return; }
                                match e.key().as_str() {
                                    "ArrowLeft" | "ArrowUp" if i > 0 => { e.prevent_default(); move_item(i, i - 1) }
                                    "ArrowRight" | "ArrowDown" => { e.prevent_default(); move_item(i, i + 1) }
                                    _ => {}
                                }
                            }>{label(&v)}
                            <button type="button" class="chip-x" title=ui.t("action-delete") aria-label=ui.t("action-delete")
                                on:click=move |_| {
                                    let mut cur = strings();
                                    if i < cur.len() { cur.remove(i); }
                                    write_strings(cur)
                                }>{icons::close()}</button>
                        </span>
                    }).collect_view()}
                    {move || {
                        let on = strings();
                        let rest: Vec<(String, String)> = options.get().into_iter().filter(|(v, _)| !on.contains(v)).collect();
                        (!rest.is_empty() && max.is_none_or(|m| on.len() < m)).then(|| view! {
                            <select class="tags-pick" aria-label=ui.t("cms-tag-add")
                                on:change=move |e| {
                                    let sel = event_target::<web_sys::HtmlSelectElement>(&e);
                                    let v = sel.value();
                                    sel.set_value("");
                                    if v.is_empty() { return; }
                                    let mut cur = strings();
                                    if !cur.contains(&v) { cur.push(v); }
                                    write_strings(cur)
                                }>
                                <option value="" selected=true>{ui.t("cms-tag-add")}</option>
                                {rest.into_iter().map(|(v, l)| view! { <option value=v>{l}</option> }).collect_view()}
                            </select>
                        })
                    }}
                    // Nombre choisi sur le maximum du schéma ; liste pleine : dit pourquoi on ne peut plus ajouter.
                    {move || max.map(|m| {
                        let n = strings().len();
                        let full = n >= m;
                        let tip = if full { ui.now("cms-ref-full", &[("max", m.to_string())]) } else { String::new() };
                        view! {
                            <span class="cms-refs-count muted small" class:is-full=full title=tip>
                                {format!("{n} / {m}")}
                            </span>
                        }
                    })}
                </div>
            }
            .into_any()
        }
        Kind::Object | Kind::ObjectList | Kind::Blocks => ().into_any(),
    }
}

/// Liste déroulante d'une valeur ; une valeur absente des choix reste affichée.
#[component]
fn SelectOne(
    options: Signal<Vec<(String, String)>>,
    value: Signal<String>,
    set: Callback<String>,
) -> impl IntoView {
    view! {
        <div class="select">
            <select class="input" on:change=move |e| set.run(event_target_value(&e))>
                {move || {
                    let cur = value.get();
                    let mut list = options.get();
                    if !cur.is_empty() && !list.iter().any(|(v, _)| *v == cur) {
                        list.insert(0, (cur.clone(), cur.clone()));
                    }
                    let empty = cur.is_empty();
                    let first = view! { <option value="" prop:selected=empty>"—"</option> };
                    let rest = list.into_iter().map(|(v, l)| {
                        let on = v == cur;
                        view! { <option value=v prop:selected=on>{l}</option> }
                    }).collect_view();
                    view! { {first}{rest} }
                }}
            </select>
        </div>
    }
}

/// Liste de textes : pastilles (× pour retirer), champ pour ajouter (Entrée).
#[component]
fn TagsInput(items: Signal<Vec<String>>, set: Callback<Vec<String>>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let dragging = RwSignal::new(None::<usize>);
    let input = NodeRef::<leptos::html::Input>::new();
    // Texte saisi ajouté (Entrée, virgule, sortie du champ) ; un doublon est signalé, pas perdu.
    let add_text = move |el: &web_sys::HtmlInputElement| {
        let t = el.value().trim().trim_end_matches(',').trim().to_string();
        if t.is_empty() {
            return;
        }
        let mut v = items.get_untracked();
        if v.contains(&t) {
            el.set_custom_validity(&ui.now("cms-tag-duplicate", &[]));
            el.report_validity();
            return;
        }
        el.set_custom_validity("");
        el.set_value("");
        v.push(t);
        set.run(v);
    };
    let move_item = move |from: usize, to: usize| {
        let mut v = items.get_untracked();
        if from < v.len() && to < v.len() && from != to {
            let it = v.remove(from);
            v.insert(to, it);
            set.run(v);
        }
    };
    view! {
        <div class="tags-input">
            {move || {
                let list = items.get();
                let n = list.len();
                list.into_iter().enumerate().map(|(i, t)| {
                    let t2 = t.clone();
                    view! {
                        <span class="chip chip--tag" tabindex="0" draggable="true" title=ui.t("cms-tag-help")
                            class:is-dragging=move || dragging.get() == Some(i)
                            on:dragstart=move |e: ev::DragEvent| {
                                dragging.set(Some(i));
                                if let Some(dt) = e.data_transfer() { let _ = dt.set_data("text/plain", ""); }
                            }
                            on:dragend=move |_| dragging.set(None)
                            on:dragover=move |e: ev::DragEvent| if dragging.get_untracked().is_some() { e.prevent_default() }
                            on:drop=move |e: ev::DragEvent| {
                                if let Some(from) = dragging.get_untracked() { e.prevent_default(); dragging.set(None); move_item(from, i) }
                            }
                            // Double-clic : la pastille repasse dans le champ pour être corrigée.
                            on:dblclick=move |_| {
                                let mut v = items.get_untracked();
                                if i < v.len() { v.remove(i); set.run(v); }
                                if let Some(el) = input.get_untracked() { el.set_value(&t2); let _ = el.focus(); }
                            }
                            on:keydown=move |e: ev::KeyboardEvent| {
                                if !e.alt_key() { return; }
                                let to = match e.key().as_str() {
                                    "ArrowLeft" | "ArrowUp" if i > 0 => i - 1,
                                    "ArrowRight" | "ArrowDown" if i + 1 < n => i + 1,
                                    _ => return,
                                };
                                e.prevent_default();
                                move_item(i, to);
                            }>{t}
                            <button type="button" class="chip-x" title=ui.t("action-delete") aria-label=ui.t("action-delete")
                                on:click=move |e| {
                                    e.prevent_default();
                                    let mut v = items.get_untracked();
                                    if i < v.len() { v.remove(i); }
                                    set.run(v);
                                }>{icons::close()}</button>
                        </span>
                    }
                }).collect_view()
            }}
            <input class="tags-add" type="text" placeholder=ui.t("cms-tag-add") node_ref=input
                on:keydown=move |e: ev::KeyboardEvent| {
                    if e.key() != "Enter" && e.key() != "," { return; }
                    e.prevent_default();
                    add_text(&event_target::<web_sys::HtmlInputElement>(&e));
                }
                on:input=move |e| { event_target::<web_sys::HtmlInputElement>(&e).set_custom_validity(""); }
                on:blur=move |e| { add_text(&event_target::<web_sys::HtmlInputElement>(&e)); }/>
        </div>
    }
}

/// Texte sans balises HTML (résumé d'une carte repliée).
fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut inside = false;
    for c in s.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// Liste d'images (galerie) : vignettes dans l'ordre de la liste ; clic : remplacer ; ✕ : retirer ;
/// glisser une vignette (ou Alt+flèches) : changer l'ordre ; « Ajouter » : plusieurs médias à la
/// fois ; fichiers déposés : importés dans les médias puis ajoutés.
#[component]
fn Gallery(
    items: Signal<Vec<String>>,
    set: Callback<Vec<String>>,
    images: bool,
    max: Option<usize>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let base = crate::library::canvas_base(ui, &ui.site_path().unwrap_or_default());
    let dragging = RwSignal::new(None::<usize>);
    let over = RwSignal::new(None::<usize>);
    let dropping = RwSignal::new(false);
    let full = move || max.is_some_and(|m| items.with(Vec::len) >= m);
    let move_item = move |from: usize, to: usize| {
        let mut v = items.get_untracked();
        if from < v.len() && to < v.len() && from != to {
            let it = v.remove(from);
            v.insert(to, it);
            set.run(v);
        }
    };
    let append = move |urls: Vec<String>| {
        let mut v = items.get_untracked();
        for u in urls {
            if max.is_some_and(|m| v.len() >= m) {
                break;
            }
            if !v.contains(&u) {
                v.push(u);
            }
        }
        set.run(v);
    };
    let import = move |fs: Vec<web_sys::File>| {
        let Some(p) = ui.site_path() else { return };
        spawn_local(async move {
            let mut urls = Vec::new();
            for f in fs {
                let Ok(bytes) = crate::files::read(&f).await else {
                    continue;
                };
                match crate::api::edit_import_media(&p, &f.name(), &bytes).await {
                    Ok(m) => urls.push(m.url),
                    Err(e) => ui.fail(e),
                }
            }
            if !urls.is_empty() {
                ui.media_rev.update(|n| *n += 1);
                append(urls);
            }
        });
    };
    view! {
        <div class="cms-gallery" class:is-dropping=move || dropping.get() role="list"
            on:dragover=move |e: ev::DragEvent| {
                if crate::files::has_files(&e) { e.prevent_default(); dropping.set(true); }
            }
            on:dragleave=move |_| dropping.set(false)
            on:drop=move |e: ev::DragEvent| {
                dropping.set(false);
                if crate::files::has_files(&e) {
                    e.prevent_default();
                    import(crate::files::list(e.data_transfer().and_then(|dt| dt.files())));
                }
            }>
            {move || {
                let v = items.get();
                let n = v.len();
                v.into_iter().enumerate().map(|(i, u)| {
                    let name = u.rsplit('/').next().unwrap_or(&u).to_string();
                    let is_img = images || is_image(&u);
                    let src = {
                        let u = u.clone();
                        move || base.get().map(|b| crate::library::thumb_src(&b, u.trim()))
                    };
                    view! {
                        <div class="cms-gallery__item" role="listitem" draggable="true"
                            class:is-dragging=move || dragging.get() == Some(i)
                            class:is-over=move || over.get() == Some(i) && dragging.get().is_some_and(|d| d != i)
                            on:dragstart=move |e: ev::DragEvent| {
                                dragging.set(Some(i));
                                if let Some(dt) = e.data_transfer() {
                                    dt.set_effect_allowed("move");
                                    let _ = dt.set_data("text/plain", "");
                                }
                            }
                            on:dragend=move |_| { dragging.set(None); over.set(None); }
                            on:dragover=move |e: ev::DragEvent| {
                                if dragging.get_untracked().is_some() { e.prevent_default(); over.set(Some(i)); }
                            }
                            on:drop=move |e: ev::DragEvent| {
                                if let Some(from) = dragging.get_untracked() {
                                    e.prevent_default();
                                    e.stop_propagation();
                                    dragging.set(None);
                                    over.set(None);
                                    move_item(from, i);
                                }
                            }>
                            <button type="button" class="cms-gallery__thumb" title=format!("{u}\n{}", ui.now("cms-gallery-replace", &[]))
                                aria-label=ui.tx("cms-gallery-item", &[("n", (i + 1).to_string()), ("name", name.clone())])
                                on:click=move |_| crate::library::pick_media(ui, images, None, move |url| {
                                    let mut v = items.get_untracked();
                                    if i < v.len() { v[i] = url; set.run(v); }
                                })
                                on:keydown=move |e: ev::KeyboardEvent| {
                                    if !e.alt_key() { return; }
                                    let to = match e.key().as_str() {
                                        "ArrowLeft" | "ArrowUp" if i > 0 => i - 1,
                                        "ArrowRight" | "ArrowDown" if i + 1 < n => i + 1,
                                        _ => return,
                                    };
                                    e.prevent_default();
                                    move_item(i, to);
                                }>
                                {if is_img {
                                    view! { {move || src().map(|s| view! { <img src=s alt="" draggable="false" loading="lazy"/> })} }.into_any()
                                } else {
                                    view! { <span class="cms-gallery__file">{icons::file()}<span>{name.clone()}</span></span> }.into_any()
                                }}
                            </button>
                            <span class="cms-gallery__index" aria-hidden="true">{i + 1}</span>
                            <button type="button" class="cms-gallery__remove" title=ui.t("cms-gallery-remove") aria-label=ui.t("cms-gallery-remove")
                                on:click=move |_| {
                                    let mut v = items.get_untracked();
                                    if i < v.len() { v.remove(i); set.run(v); }
                                }>{icons::close()}</button>
                        </div>
                    }
                }).collect_view()
            }}
            <button type="button" class="cms-gallery__add" disabled=full
                title=ui.t("cms-gallery-add-help") on:click=move |_| crate::library::pick_media_many(ui, images, None, append)>
                {icons::plus()}<span>{ui.t("cms-gallery-add")}</span>
            </button>
        </div>
        <p class="cms-gallery__hint muted">{move || {
            let n = items.with(Vec::len);
            let count = ui.tx(if images { "cms-gallery-count" } else { "cms-gallery-count-files" }, &[("count", n.to_string())]);
            if n > 1 { format!("{count} · {}", ui.now("cms-gallery-hint", &[])) } else { count }
        }}</p>
    }
}

/// Valeur d'un champ d'une définition, à la création d'un élément.
fn defaults_of(fields: &[CmsField]) -> serde_json::Map<String, Value> {
    fields
        .iter()
        .filter_map(|f| f.default.clone().map(|d| (f.name.clone(), d)))
        .collect()
}

/// Liste d'objets ou blocs : une carte par élément (type, monter, descendre, supprimer, champs),
/// ajout en bas (choix du type pour des blocs).
fn repeat_view(
    ui: Ui,
    f: CmsField,
    kind: Kind,
    value: Signal<Option<Value>>,
    set: Callback<Option<Value>>,
    cols: Cols,
    head: AnyView,
) -> AnyView {
    let name = f.name.clone();
    let blocks = kind == Kind::Blocks;
    let key = StoredValue::new(
        f.options
            .get("blockKey")
            .and_then(Value::as_str)
            .unwrap_or("_block")
            .to_string(),
    );
    // Blocs sans `list` : un seul bloc (objet).
    let single = blocks && !f.list;
    let fs = StoredValue::new(f);
    let items = move || -> Vec<Value> {
        match value.get() {
            Some(Value::Array(a)) => a,
            Some(v @ Value::Object(_)) => vec![v],
            _ => Vec::new(),
        }
    };
    let write = move |list: Vec<Value>| {
        if single {
            set.run(list.into_iter().next());
        } else {
            set.run((!list.is_empty()).then_some(Value::Array(list)));
        }
    };
    let current = move || -> Vec<Value> {
        match value.get_untracked() {
            Some(Value::Array(a)) => a,
            Some(v @ Value::Object(_)) => vec![v],
            _ => Vec::new(),
        }
    };
    let def_of = move |item: &Value| -> Option<CmsField> {
        if !blocks {
            return None;
        }
        let t = item
            .get(key.get_value())
            .and_then(Value::as_str)?
            .to_string();
        fs.with_value(|f| f.fields.iter().find(|b| b.name == t).cloned())
    };
    let add = move |e: leptos::ev::MouseEvent| {
        if blocks {
            use crate::ctxmenu::{CtxItem, open};
            let defs = fs.with_value(|f| f.fields.clone());
            let items: Vec<CtxItem> = defs
                .into_iter()
                .map(|d| {
                    let label = label_of(&d);
                    CtxItem::new(label, move || {
                        let mut o = defaults_of(&d.fields);
                        o.insert(key.get_value(), Value::String(d.name.clone()));
                        let mut list = if single { Vec::new() } else { current() };
                        list.push(Value::Object(o));
                        write(list);
                    })
                })
                .collect();
            open(ui, &e, items);
        } else {
            let o = fs.with_value(|f| defaults_of(&f.fields));
            let mut list = current();
            list.push(Value::Object(o));
            write(list);
        }
    };
    // Cartes repliées (résumé sur une ligne) ; carte glissée (ordre).
    let folded = RwSignal::new(std::collections::BTreeSet::<usize>::new());
    let summary = |item: &Value| -> String {
        item.as_object()
            .and_then(|o| {
                o.iter()
                    .filter(|(k, _)| !k.starts_with('_'))
                    .find_map(|(_, v)| {
                        v.as_str()
                            .filter(|s| !s.trim().is_empty())
                            .map(str::to_string)
                    })
            })
            .map(|s| {
                let t: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
                let t = strip_tags(&t);
                if t.chars().count() > 60 {
                    format!("{}…", t.chars().take(60).collect::<String>())
                } else {
                    t
                }
            })
            .unwrap_or_default()
    };
    view! {
        <div class="cms-item-field cms-repeat" data-field=name data-sort-list>
            <div class="cms-field-head">
                {head}
                {move || (items().len() > 1).then(|| {
                    let all = move || folded.with(|f| f.len() >= items().len());
                    view! {
                        <button type="button" class="icon-btn icon-btn--small cms-repeat-fold-all"
                            title=move || ui.now(if all() { "cms-repeat-unfold-all" } else { "cms-repeat-fold-all" }, &[])
                            aria-label=move || ui.now(if all() { "cms-repeat-unfold-all" } else { "cms-repeat-fold-all" }, &[])
                            on:click=move |_| if all() { folded.set(Default::default()) } else { folded.set((0..items().len()).collect()) }>
                            {move || if all() { icons::chevron_down() } else { icons::chevron_up() }}</button>
                    }
                })}
            </div>
            {move || {
                let list = items();
                list.into_iter().enumerate().map(|(i, item)| {
                    let def = def_of(&item);
                    let title = if blocks {
                        def.as_ref().map(label_of).unwrap_or_else(|| {
                            item.get(key.get_value()).and_then(Value::as_str).unwrap_or("?").to_string()
                        })
                    } else {
                        format!("{}", i + 1)
                    };
                    let subs: Option<Vec<CmsField>> = if blocks {
                        def.map(|d| d.fields)
                    } else {
                        Some(fs.with_value(|f| f.fields.clone()))
                    };
                    let remove = move |_| {
                        let mut list = current();
                        if i < list.len() {
                            list.remove(i);
                            write(list);
                        }
                    };
                    let body = match subs {
                        Some(subs) => subs.into_iter().filter(|s| !s.hidden).map(|s| {
                            let k = StoredValue::new(s.name.clone());
                            let sub_value = Signal::derive(move || {
                                let list = match value.get() {
                                    Some(Value::Array(a)) => a,
                                    Some(v @ Value::Object(_)) => vec![v],
                                    _ => Vec::new(),
                                };
                                list.get(i).and_then(|o| o.get(k.get_value()).cloned())
                            });
                            let sub_set = Callback::new(move |v: Option<Value>| {
                                let mut list = current();
                                let Some(Value::Object(o)) = list.get_mut(i) else { return };
                                match v {
                                    Some(v) => { o.insert(k.get_value(), v); }
                                    None => { o.remove(&k.get_value()); }
                                }
                                write(list);
                            });
                            field_row(s, sub_value, sub_set, cols, None)
                        }).collect_view().into_any(),
                        // Type de bloc inconnu du schéma : modifié en JSON.
                        None => {
                            let text = serde_json::to_string_pretty(&item).unwrap_or_default();
                            view! {
                                <textarea class="input cms-textarea cms-json" rows="5" spellcheck="false" prop:value=text
                                    on:change=move |e| {
                                        if let Ok(v) = serde_json::from_str::<Value>(&event_target_value(&e)) {
                                            let mut list = current();
                                            if i < list.len() {
                                                list[i] = v;
                                                write(list);
                                            }
                                        }
                                    }></textarea>
                            }.into_any()
                        }
                    };
                    let short = summary(&item);
                    let duplicate = move |_| {
                        let mut list = current();
                        if let Some(it) = list.get(i).cloned() {
                            list.insert(i + 1, it);
                            write(list);
                        }
                    };
                    let is_folded = move || folded.with(|f| f.contains(&i));
                    view! {
                        <div class="cms-repeat-item" data-index=i class:is-folded=is_folded data-sort-row>
                            <div class="cms-repeat-head">
                                {crate::sortable::grip(ui, Callback::new(move |(from, to): (usize, usize)| write(crate::sortable::moved(current(), from, to))))}
                                <button type="button" class="cms-repeat-toggle" aria-expanded=move || (!is_folded()).to_string()
                                    on:click=move |_| folded.update(|f| { if !f.remove(&i) { f.insert(i); } })>
                                    {move || if is_folded() { icons::chevron_right() } else { icons::chevron_down() }}
                                    <span class="cms-repeat-title">{title}</span>
                                    {move || is_folded().then(|| view! { <span class="cms-repeat-summary muted">{short.clone()}</span> })}
                                </button>
                                <button type="button" class="icon-btn icon-btn--small" title=ui.t("cms-repeat-duplicate") aria-label=ui.t("cms-repeat-duplicate")
                                    on:click=duplicate>{icons::copy()}</button>
                                <button type="button" class="icon-btn icon-btn--small" title=ui.t("cms-repeat-remove") aria-label=ui.t("cms-repeat-remove")
                                    on:click=remove>{icons::trash()}</button>
                            </div>
                            <div class="cms-repeat-body" hidden=is_folded>{body}</div>
                        </div>
                    }
                }).collect_view()
            }}
            {move || (!single || items().is_empty()).then(|| view! {
                <button type="button" class="btn btn--small cms-repeat-add" on:click=add>
                    {icons::plus()}{ui.t(if blocks { "cms-repeat-add-block" } else { "cms-repeat-add" })}</button>
            })}
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listes_en_lignes() {
        use serde_json::json;
        assert!(matches!(
            infer(Some(&json!([3, 1.5]))),
            Kind::ValueList { date: false }
        ));
        assert!(matches!(
            infer(Some(&json!(["2026-01-02", "2026-03-04"]))),
            Kind::ValueList { date: true }
        ));
        assert!(matches!(infer(Some(&json!(["a", "b"]))), Kind::List));
        let f: CmsField =
            serde_json::from_value(json!({ "name": "notes", "kind": "number", "list": true }))
                .unwrap();
        assert!(matches!(kind_of(&f, None), Kind::ValueList { date: false }));
    }

    #[test]
    fn formats_de_date() {
        let p = parse_date("yyyy-MM-dd'T'HH:mm:ss", "2024-05-01T10:30:05").unwrap();
        assert_eq!((p.y, p.mo, p.d, p.h, p.mi, p.s), (2024, 5, 1, 10, 30, 5));
        assert_eq!(format_date("yyyy-MM-dd'T'HH:mm", p), "2024-05-01T10:30");
        assert_eq!(format_date("dd/MM/yy", p), "01/05/24");
        assert_eq!(format_date("d 'h''' H", p), "1 h' 10");
        assert!(parse_date("yyyy-MM-dd", "2024-05-01T10:30").is_none());
        assert_eq!(iso_parts("2024-05-01 10:30:00Z").map(|p| p.mi), Some(30));
        assert_eq!(iso_parts("2024-05-01").map(|p| (p.d, p.h)), Some((1, 0)));
    }

    #[test]
    fn modeles() {
        let item = serde_json::json!({ "name": "a.md", "fields": { "slug": "a", "seo": { "title": "T" } } });
        assert_eq!(
            interpolate("{fields.slug}|{slug}|{name}|{seo.title}|{x}", &item),
            "a|a|a.md|T|"
        );
        let f = CmsField {
            name: "s".into(),
            kind: Some("select".into()),
            options: serde_json::json!({ "values": ["a", { "name": "b", "label": "Bé" }, { "value": 3 }] }),
            ..Default::default()
        };
        assert_eq!(
            choices(&f),
            vec![
                ("a".into(), "a".into()),
                ("b".into(), "Bé".into()),
                ("3".into(), "3".into())
            ]
        );
    }
}

/// Valeurs en lignes (D-139) : une ligne par valeur (texte, nombre ou date selon `input`), ordre
/// changé par les flèches ou Alt+flèches, ligne retirée, valeur ajoutée par le champ du bas
/// (Entrée).
#[component]
pub fn RowsEditor(
    #[prop(into)] items: Signal<Vec<String>>,
    set: Callback<Vec<String>>,
    #[prop(default = "text")] input: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let move_row = move |i: usize, d: isize| {
        let mut v = items.get_untracked();
        let j = i as isize + d;
        if j < 0 || j as usize >= v.len() {
            return;
        }
        v.swap(i, j as usize);
        set.run(v);
    };
    let add = move |el: web_sys::HtmlInputElement| {
        let t = el.value();
        if t.trim().is_empty() {
            return;
        }
        let mut v = items.get_untracked();
        v.push(t.trim().to_string());
        set.run(v);
        el.set_value("");
    };
    view! {
        <div class="rows-editor" role="list" data-sort-list>
            {move || {
                let list = items.get();
                list.into_iter().enumerate().map(|(i, val)| view! {
                    <div class="rows-editor__row" role="listitem" data-sort-row>
                        {crate::sortable::grip(ui, Callback::new(move |(from, to): (usize, usize)| set.run(crate::sortable::moved(items.get_untracked(), from, to))))}
                        <input class="input" type=input prop:value=val step="any"
                            aria-label=ui.tx("rows-item", &[("n", (i + 1).to_string())])
                            on:change=move |e| {
                                let mut v = items.get_untracked();
                                if let Some(x) = v.get_mut(i) { *x = event_target_value(&e); }
                                set.run(v);
                            }
                            on:keydown=move |e: leptos::ev::KeyboardEvent| {
                                if e.alt_key() && matches!(e.key().as_str(), "ArrowUp" | "ArrowDown") {
                                    e.prevent_default();
                                    move_row(i, if e.key() == "ArrowUp" { -1 } else { 1 });
                                }
                            }/>
                        <button type="button" class="icon-btn icon-btn--small" title=ui.t("action-remove") aria-label=ui.t("action-remove")
                            on:click=move |_| { let mut v = items.get_untracked(); if i < v.len() { v.remove(i); } set.run(v); }>{icons::trash()}</button>
                    </div>
                }).collect_view()
            }}
            <input class="input rows-editor__add" type=input step="any" placeholder=ui.t("rows-add")
                aria-label=ui.t("rows-add")
                on:keydown=move |e: leptos::ev::KeyboardEvent| {
                    if e.key() == "Enter" {
                        e.prevent_default();
                        if let Some(el) = e.target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlInputElement>(t).ok()) { add(el) }
                    }
                }
                on:change=move |e| {
                    if let Some(el) = e.target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlInputElement>(t).ok()) { add(el) }
                }/>
        </div>
    }
}
