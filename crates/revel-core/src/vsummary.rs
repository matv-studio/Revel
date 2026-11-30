//! Résumé en clair de ce qu'une version change (D-209, audit § 11) : deux états du site comparés
//! (document du site et fichiers), par nature — pages, gabarits, composants, styles (styles de
//! texte, couleurs, autres règles), contenus des collections, médias, réglages du site — au lieu
//! de la liste des fichiers et de leurs lignes (gardée sous « Détails techniques »).

use revel_model::{Node, Site};
use revel_protocol::{SummaryDetail, SummaryGroup, SummaryItem, VersionSummary};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Détails au plus par élément (les autres comptés dans « et N autres »).
const MAX_DETAILS: usize = 4;

fn detail(key: &str, args: &[(&str, String)]) -> SummaryDetail {
    SummaryDetail {
        key: key.into(),
        args: args
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    }
}

fn item(change: &str, name: String, details: Vec<SummaryDetail>) -> SummaryItem {
    let mut details = details;
    if details.len() > MAX_DETAILS {
        let more = details.len() - (MAX_DETAILS - 1);
        details.truncate(MAX_DETAILS - 1);
        details.push(detail("version-sum-more", &[("n", more.to_string())]));
    }
    SummaryItem {
        change: change.into(),
        name,
        details,
    }
}

/// Élément d'un arbre : nature, texte propre, source (image), autres attributs, parent, rang.
#[derive(Clone, PartialEq)]
struct Info {
    text: String,
    src: Option<String>,
    attrs: String,
    classes: Vec<String>,
    parent: Option<String>,
}

fn attr<'a>(attrs: &'a [revel_model::Attr], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|a| a.name == name)
        .and_then(|a| a.value.as_deref())
}

/// Éléments identifiés d'un arbre, et ordre des enfants de chaque parent.
fn index(body: &[Node]) -> (HashMap<String, Info>, HashMap<Option<String>, Vec<String>>) {
    let mut map = HashMap::new();
    let mut order: HashMap<Option<String>, Vec<String>> = HashMap::new();
    fn walk(
        nodes: &[Node],
        parent: Option<&str>,
        map: &mut HashMap<String, Info>,
        order: &mut HashMap<Option<String>, Vec<String>>,
    ) {
        for n in nodes {
            match n {
                Node::Element {
                    id,
                    attrs,
                    children,
                    ..
                }
                | Node::Use {
                    id,
                    attrs,
                    children,
                    ..
                } => {
                    // Utilisation d'un composant : valeurs de ses variables comptées comme textes.
                    let args = match n {
                        Node::Use { args, variant, .. } => format!("{args:?}{variant:?}"),
                        _ => String::new(),
                    };
                    let text: String = children
                        .iter()
                        .filter_map(|c| match c {
                            Node::Text { text } => Some(text.trim()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                        + &args;
                    let rest: Vec<String> = attrs
                        .iter()
                        .filter(|a| !matches!(a.name.as_str(), "src" | "class" | "id"))
                        .map(|a| format!("{}={:?}", a.name, a.value))
                        .collect();
                    let classes = attr(attrs, "class")
                        .map(|c| c.split_whitespace().map(str::to_string).collect())
                        .unwrap_or_default();
                    let next = match id {
                        Some(i) => {
                            order
                                .entry(parent.map(str::to_string))
                                .or_default()
                                .push(i.clone());
                            map.insert(
                                i.clone(),
                                Info {
                                    text,
                                    src: attr(attrs, "src").map(str::to_string),
                                    attrs: rest.join(";"),
                                    classes,
                                    parent: parent.map(str::to_string),
                                },
                            );
                            Some(i.as_str())
                        }
                        None => parent,
                    };
                    walk(children, next, map, order);
                }
                Node::Image(img) => {
                    if let Some(i) = &img.id {
                        order
                            .entry(parent.map(str::to_string))
                            .or_default()
                            .push(i.clone());
                        map.insert(
                            i.clone(),
                            Info {
                                text: img
                                    .alt
                                    .as_deref()
                                    .and_then(revel_edit::canvas::literal)
                                    .unwrap_or_default(),
                                src: Some(img.src.clone()),
                                attrs: String::new(),
                                classes: img
                                    .class
                                    .as_deref()
                                    .and_then(revel_edit::canvas::literal)
                                    .map(|c| c.split_whitespace().map(str::to_string).collect())
                                    .unwrap_or_default(),
                                parent: parent.map(str::to_string),
                            },
                        );
                    }
                }
                Node::Each {
                    children, empty, ..
                } => {
                    walk(children, parent, map, order);
                    walk(empty, parent, map, order);
                }
                Node::SetBlock { children, .. } => walk(children, parent, map, order),
                Node::If {
                    then, otherwise, ..
                } => {
                    walk(then, parent, map, order);
                    walk(otherwise, parent, map, order);
                }
                _ => {}
            }
        }
    }
    walk(body, None, &mut map, &mut order);
    (map, order)
}

/// Longueur de la plus longue sous-suite croissante (éléments restés dans l'ordre).
fn lis(v: &[usize]) -> usize {
    let mut tails: Vec<usize> = Vec::new();
    for &x in v {
        match tails.binary_search(&x) {
            Ok(_) => {}
            Err(i) if i == tails.len() => tails.push(x),
            Err(i) => tails[i] = x,
        }
    }
    tails.len()
}

/// Changements d'un arbre : textes, images, éléments ajoutés, retirés, déplacés, réglés.
fn tree_details(old: &[Node], new: &[Node]) -> Vec<SummaryDetail> {
    let (a, ao) = index(old);
    let (b, bo) = index(new);
    let mut texts = 0;
    let mut images = 0;
    let mut settings = 0;
    let mut moved = 0;
    for (id, x) in &a {
        let Some(y) = b.get(id) else { continue };
        if x.text != y.text {
            texts += 1;
        }
        if x.src != y.src {
            images += 1;
        }
        if x.attrs != y.attrs {
            settings += 1;
        }
        if x.parent != y.parent {
            moved += 1;
        }
    }
    // Ordre changé entre éléments restés sous le même parent.
    for (parent, list) in &bo {
        let Some(before) = ao.get(parent) else {
            continue;
        };
        let pos: HashMap<&String, usize> = before.iter().enumerate().map(|(i, x)| (x, i)).collect();
        let seq: Vec<usize> = list
            .iter()
            .filter(|id| a.get(*id).is_some_and(|x| &x.parent == parent))
            .filter_map(|id| pos.get(id).copied())
            .collect();
        moved += seq.len() - lis(&seq);
    }
    // Ajoutés ou retirés : seulement les plus hauts (leurs enfants viennent avec eux).
    let top = |m: &HashMap<String, Info>, other: &HashMap<String, Info>| {
        m.iter()
            .filter(|(id, _)| !other.contains_key(*id))
            .filter(|(_, x)| {
                x.parent
                    .as_ref()
                    .is_none_or(|p| other.contains_key(p) || !m.contains_key(p))
            })
            .count()
    };
    let added = top(&b, &a);
    let removed = top(&a, &b);
    let mut out = Vec::new();
    for (n, key) in [
        (texts, "version-sum-texts"),
        (images, "version-sum-images"),
        (added, "version-sum-added"),
        (removed, "version-sum-removed"),
        (moved, "version-sum-moved"),
        (settings, "version-sum-settings"),
    ] {
        if n > 0 {
            out.push(detail(key, &[("n", n.to_string())]));
        }
    }
    out
}

fn page_name(p: &revel_model::Page) -> String {
    p.name
        .clone()
        .or_else(|| {
            p.props
                .get("title")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| p.path.clone())
}

fn json<T: serde::Serialize>(v: &T) -> serde_json::Value {
    serde_json::to_value(v).unwrap_or_default()
}

/// Pages, gabarits, composants : (rubrique, éléments).
fn trees(old: &Site, new: &Site, styled: &HashMap<String, usize>, out: &mut Vec<SummaryGroup>) {
    // Pages.
    let mut items = Vec::new();
    for p in &new.pages {
        match old.pages.iter().find(|o| o.id == p.id) {
            None => items.push(item(
                "added",
                page_name(p),
                vec![detail("version-sum-new-page", &[("path", p.path.clone())])],
            )),
            Some(o) => {
                let mut d = Vec::new();
                if o.path != p.path {
                    d.push(detail(
                        "version-sum-address",
                        &[("from", o.path.clone()), ("to", p.path.clone())],
                    ));
                }
                d.extend(tree_details(&o.body, &p.body));
                if let Some(n) = styled.get(&format!("page:{}", p.id)) {
                    d.push(detail("version-sum-look", &[("n", n.to_string())]));
                }
                if json(&o.props) != json(&p.props)
                    || o.layout != p.layout
                    || o.draft != p.draft
                    || json(&o.code) != json(&p.code)
                {
                    d.push(detail("version-sum-page-settings", &[]));
                }
                if d.is_empty() && json(o) != json(p) {
                    d.push(detail("version-sum-changed", &[]));
                }
                if !d.is_empty() {
                    items.push(item("modified", page_name(p), d));
                }
            }
        }
    }
    for o in old
        .pages
        .iter()
        .filter(|o| !new.pages.iter().any(|p| p.id == o.id))
    {
        items.push(item("deleted", page_name(o), Vec::new()));
    }
    push(out, "pages", items);
    // Gabarits.
    let mut items = Vec::new();
    for l in &new.layouts {
        match old.layouts.iter().find(|o| o.id == l.id) {
            None => items.push(item("added", l.id.clone(), Vec::new())),
            Some(o) => {
                let mut d = tree_details(&o.body, &l.body);
                if let Some(n) = styled.get(&format!("layout:{}", l.id)) {
                    d.push(detail("version-sum-look", &[("n", n.to_string())]));
                }
                if d.is_empty() && json(o) != json(l) {
                    d.push(detail("version-sum-changed", &[]));
                }
                if !d.is_empty() {
                    items.push(item("modified", l.id.clone(), d));
                }
            }
        }
    }
    for o in old
        .layouts
        .iter()
        .filter(|o| !new.layouts.iter().any(|l| l.id == o.id))
    {
        items.push(item("deleted", o.id.clone(), Vec::new()));
    }
    push(out, "layouts", items);
    // Composants.
    let name = |c: &revel_model::Component| c.name.clone().unwrap_or_else(|| c.id.clone());
    let mut items = Vec::new();
    for c in &new.components {
        match old.components.iter().find(|o| o.id == c.id) {
            None => items.push(item("added", name(c), Vec::new())),
            Some(o) => {
                let mut d = tree_details(&o.body, &c.body);
                if let Some(n) = styled.get(&format!("component:{}", c.id)) {
                    d.push(detail("version-sum-look", &[("n", n.to_string())]));
                }
                if json(&o.props) != json(&c.props) {
                    d.push(detail("version-sum-variables", &[]));
                }
                if json(&o.variants) != json(&c.variants) {
                    d.push(detail("version-sum-variants", &[]));
                }
                if d.is_empty() && json(o) != json(c) {
                    d.push(detail("version-sum-changed", &[]));
                }
                if !d.is_empty() {
                    items.push(item("modified", name(c), d));
                }
            }
        }
    }
    for o in old
        .components
        .iter()
        .filter(|o| !new.components.iter().any(|c| c.id == o.id))
    {
        items.push(item("deleted", name(o), Vec::new()));
    }
    push(out, "components", items);
}

fn push(out: &mut Vec<SummaryGroup>, kind: &str, items: Vec<SummaryItem>) {
    if !items.is_empty() {
        out.push(SummaryGroup {
            kind: kind.into(),
            items,
        });
    }
}

/// Règles par (sélecteur, média) : déclarations (propriété → valeur).
fn rules(s: &Site) -> BTreeMap<(String, Option<String>), BTreeMap<String, String>> {
    let mut m: BTreeMap<(String, Option<String>), BTreeMap<String, String>> = BTreeMap::new();
    for r in s.style_rules() {
        let e = m.entry((r.selector.clone(), r.media.clone())).or_default();
        for d in &r.decls {
            e.insert(d.prop.clone(), d.value.clone());
        }
    }
    m
}

/// Première classe d'un sélecteur (`.titre:hover` → `titre`).
fn first_class(sel: &str) -> Option<String> {
    let i = sel.find('.')?;
    let rest = &sel[i + 1..];
    let end = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
        .unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_string())
}

/// Propriétés changées entre deux jeux de déclarations : (propriété, avant, après).
fn changed(
    a: Option<&BTreeMap<String, String>>,
    b: Option<&BTreeMap<String, String>>,
) -> Vec<(String, String, String)> {
    let empty = BTreeMap::new();
    let (a, b) = (a.unwrap_or(&empty), b.unwrap_or(&empty));
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| {
            (
                k.clone(),
                a.get(k).cloned().unwrap_or_default(),
                b.get(k).cloned().unwrap_or_default(),
            )
        })
        .collect()
}

/// Styles : styles de texte, couleurs, polices, autres règles (celles d'un calque comptées dans
/// sa page : `styled`).
fn styles(
    old: &Site,
    new: &Site,
    styled: &mut HashMap<String, usize>,
    out: &mut Vec<SummaryGroup>,
) {
    let (ra, rb) = (rules(old), rules(new));
    let mut items = Vec::new();
    let mut seen: BTreeSet<(String, Option<String>)> = BTreeSet::new();
    // Styles de texte.
    let ts_old = &old.settings.text_styles;
    let ts_new = &new.settings.text_styles;
    let style_name = |n: &str| format!("\u{1}text-style\u{1}{n}");
    for t in ts_new {
        let mine: Vec<&(String, Option<String>)> = ra
            .keys()
            .chain(rb.keys())
            .filter(|(sel, _)| first_class(sel).as_deref() == Some(t.class.as_str()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        for k in &mine {
            seen.insert((*k).clone());
        }
        match ts_old.iter().find(|o| o.class == t.class) {
            None => items.push(item("added", style_name(&t.name), Vec::new())),
            Some(o) => {
                let mut d = Vec::new();
                if o.name != t.name {
                    d.push(detail(
                        "version-sum-renamed",
                        &[("from", o.name.clone()), ("to", t.name.clone())],
                    ));
                }
                for k in &mine {
                    for (p, from, to) in changed(ra.get(*k), rb.get(*k)) {
                        d.push(detail(
                            "version-sum-value",
                            &[
                                ("prop", p),
                                ("from", from),
                                ("to", to),
                                ("media", k.1.clone().unwrap_or_default()),
                            ],
                        ));
                    }
                }
                if !d.is_empty() {
                    items.push(item("modified", style_name(&t.name), d));
                }
            }
        }
    }
    for o in ts_old
        .iter()
        .filter(|o| !ts_new.iter().any(|t| t.class == o.class))
    {
        items.push(item("deleted", style_name(&o.name), Vec::new()));
    }
    // Couleurs : variables de `:root` (clair), du mode sombre et des thèmes.
    let color_name = |v: &str| {
        format!(
            "\u{1}color\u{1}{}",
            v.trim_start_matches("--").replace(['-', '_'], " ")
        )
    };
    let is_color = |v: &str| revel_style::values::color::Rgba::parse(v).is_some();
    let roots: BTreeSet<(String, Option<String>)> = ra
        .keys()
        .chain(rb.keys())
        .filter(|(sel, _)| sel.trim() == ":root" || sel.contains("data-theme"))
        .cloned()
        .collect();
    let mut colors: BTreeMap<String, Vec<SummaryDetail>> = BTreeMap::new();
    let mut color_change: BTreeMap<String, &str> = BTreeMap::new();
    for k in &roots {
        seen.insert(k.clone());
        for (p, from, to) in changed(ra.get(k), rb.get(k)) {
            if !p.starts_with("--") || !(is_color(&from) || is_color(&to)) {
                continue;
            }
            let base = k.0.trim() == ":root" && k.1.is_none();
            let change = match (from.is_empty(), to.is_empty()) {
                (true, _) if base => "added",
                (_, true) if base => "deleted",
                _ => "modified",
            };
            color_change.entry(p.clone()).or_insert(change);
            if change == "modified" {
                let theme = if base {
                    String::new()
                } else if k.1.is_some() {
                    "dark".to_string()
                } else {
                    k.0.split('"').nth(1).unwrap_or("").to_string()
                };
                colors.entry(p.clone()).or_default().push(detail(
                    "version-sum-color",
                    &[("from", from), ("to", to), ("theme", theme)],
                ));
            } else {
                colors.entry(p.clone()).or_default();
            }
        }
    }
    for (var, d) in colors {
        let change = color_change.get(&var).copied().unwrap_or("modified");
        items.push(item(
            change,
            color_name(&var),
            if change == "modified" { d } else { Vec::new() },
        ));
    }
    // Polices : blocs `@font-face`.
    let fonts = |s: &Site| -> BTreeSet<String> {
        s.stylesheet
            .iter()
            .flat_map(|x| x.items.iter())
            .filter_map(|i| match i {
                revel_model::StyleItem::Raw { css }
                    if css.trim_start().starts_with("@font-face") =>
                {
                    Some(css.clone())
                }
                _ => None,
            })
            .collect()
    };
    if fonts(old) != fonts(new) {
        items.push(item("modified", "\u{1}fonts\u{1}".into(), Vec::new()));
    }
    // Autres règles : celles d'une classe propre à un calque comptées dans sa page, son gabarit ou
    // son composant (« apparence de N calques ») ; les autres réunies.
    let owner_of = owners_by_class(new, old);
    let mut other = 0;
    let keys: BTreeSet<&(String, Option<String>)> = ra.keys().chain(rb.keys()).collect();
    let mut per_owner: HashMap<String, BTreeSet<String>> = HashMap::new();
    for k in keys {
        if seen.contains(k) || ra.get(k) == rb.get(k) {
            continue;
        }
        match first_class(&k.0).and_then(|c| owner_of.get(&c).map(|o| (o.clone(), c))) {
            Some((owner, class)) => {
                per_owner.entry(owner).or_default().insert(class);
            }
            None => other += 1,
        }
    }
    for (owner, classes) in per_owner {
        *styled.entry(owner).or_default() += classes.len();
    }
    if other > 0 {
        items.push(item(
            "modified",
            "\u{1}other-styles\u{1}".into(),
            vec![detail("version-sum-rules", &[("n", other.to_string())])],
        ));
    }
    push(out, "styles", items);
}

/// Classe → propriétaire (`page:id`, `layout:id`, `component:id`) quand une seule partie du site
/// l'emploie (classe propre d'un calque).
fn owners_by_class(new: &Site, old: &Site) -> HashMap<String, String> {
    let mut seen: HashMap<String, BTreeSet<String>> = HashMap::new();
    for s in [new, old] {
        let mut add = |owner: String, body: &[Node]| {
            let (m, _) = index(body);
            for x in m.values() {
                for c in &x.classes {
                    seen.entry(c.clone()).or_default().insert(owner.clone());
                }
            }
        };
        for p in &s.pages {
            add(format!("page:{}", p.id), &p.body);
        }
        for l in &s.layouts {
            add(format!("layout:{}", l.id), &l.body);
        }
        for c in &s.components {
            add(format!("component:{}", c.id), &c.body);
        }
    }
    seen.into_iter()
        .filter(|(_, o)| o.len() == 1)
        .filter_map(|(c, o)| Some((c, o.into_iter().next()?)))
        .collect()
}

/// Réglages du site changés (nom, adresse, langues, points de rupture…).
fn site(old: &Site, new: &Site, out: &mut Vec<SummaryGroup>) {
    let mut items = Vec::new();
    let mut area = |key: &str, a: serde_json::Value, b: serde_json::Value| {
        if a != b {
            items.push(item("modified", format!("\u{1}area\u{1}{key}"), Vec::new()));
        }
    };
    area("name", json(&old.name), json(&new.name));
    area("address", json(&old.base_url), json(&new.base_url));
    area(
        "languages",
        json(&(&old.default_locale, &old.locales)),
        json(&(&new.default_locale, &new.locales)),
    );
    area(
        "breakpoints",
        json(&old.breakpoints),
        json(&new.breakpoints),
    );
    area("redirects", json(&old.redirects), json(&new.redirects));
    area("data", json(&old.data), json(&new.data));
    area(
        "collections",
        json(&old.collections),
        json(&new.collections),
    );
    // Réglages hors styles de texte et thèmes (comptés dans Styles).
    let rest = |s: &Site| {
        let mut v = json(&s.settings);
        if let Some(o) = v.as_object_mut() {
            o.remove("text_styles");
            o.remove("textStyles");
            o.remove("themes");
        }
        v
    };
    area("settings", rest(old), rest(new));
    push(out, "site", items);
}

/// Fichiers hors du document : contenus des collections (par entrée, champs changés), médias,
/// autres fichiers.
fn files(
    new: &Site,
    old: &Site,
    list: &[(String, String)],
    old_text: &dyn Fn(&str) -> Option<String>,
    new_text: &dyn Fn(&str) -> Option<String>,
    out: &mut Vec<SummaryGroup>,
) {
    let folders: Vec<(String, String)> = new
        .collections
        .iter()
        .chain(old.collections.iter())
        .map(|c| (c.folder.trim_end_matches('/').to_string(), c.id.clone()))
        .collect();
    let mut content = Vec::new();
    let mut media: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut other = Vec::new();
    for (path, change) in list {
        if path == revel_project::SITE_FILE {
            continue;
        }
        let file = path.rsplit('/').next().unwrap_or(path).to_string();
        if let Some((_, coll)) = folders
            .iter()
            .find(|(f, _)| !f.is_empty() && path.starts_with(&format!("{f}/")))
        {
            let front = |t: Option<String>| {
                t.and_then(|t| revel_project::front_matter(&t).ok())
                    .unwrap_or((serde_json::Value::Null, String::new()))
            };
            let (fa, ba) = front(old_text(path));
            let (fb, bb) = front(new_text(path));
            let title = |v: &serde_json::Value| {
                ["title", "name", "titre", "nom"]
                    .iter()
                    .find_map(|k| v.get(*k).and_then(|x| x.as_str()).map(str::to_string))
            };
            let name = title(&fb)
                .or_else(|| title(&fa))
                .unwrap_or_else(|| file.trim_end_matches(".md").to_string());
            let mut d = Vec::new();
            if change == "modified" {
                let keys: BTreeSet<String> = fa
                    .as_object()
                    .into_iter()
                    .chain(fb.as_object())
                    .flat_map(|o| o.keys().cloned())
                    .collect();
                let fields: Vec<String> = keys
                    .into_iter()
                    .filter(|k| fa.get(k) != fb.get(k))
                    .collect();
                if !fields.is_empty() {
                    d.push(detail(
                        "version-sum-fields",
                        &[("fields", fields.join(", "))],
                    ));
                }
                if ba.trim() != bb.trim() {
                    d.push(detail("version-sum-body", &[]));
                }
            }
            let mut it = item(change_of(change), name, d);
            it.details.insert(
                0,
                detail("version-sum-collection", &[("name", coll.clone())]),
            );
            content.push(it);
        } else if path.starts_with("media/") || is_media_file(path) {
            media.entry(change_of(change)).or_default().push(file);
        } else {
            other.push(item(change_of(change), path.clone(), Vec::new()));
        }
    }
    push(out, "content", content);
    let media_items: Vec<SummaryItem> = media
        .into_iter()
        .map(|(change, names)| {
            let n = names.len();
            let shown: Vec<String> = names.iter().take(3).cloned().collect();
            let mut d = vec![detail("version-sum-files", &[("names", shown.join(", "))])];
            if n > 3 {
                d.push(detail("version-sum-more", &[("n", (n - 3).to_string())]));
            }
            item(change, format!("\u{1}media\u{1}{n}"), d)
        })
        .collect();
    push(out, "media", media_items);
    push(out, "other", other);
}

fn change_of(c: &str) -> &'static str {
    match c {
        "added" => "added",
        "deleted" => "deleted",
        _ => "modified",
    }
}

fn is_media_file(path: &str) -> bool {
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "png"
            | "jpg"
            | "jpeg"
            | "gif"
            | "webp"
            | "avif"
            | "svg"
            | "mp4"
            | "webm"
            | "mov"
            | "mp3"
            | "wav"
            | "ogg"
            | "pdf"
            | "glb"
            | "gltf"
            | "woff"
            | "woff2"
            | "ttf"
            | "otf"
            | "json"
            | "lottie"
            | "mview"
    )
}

/// Résumé de ce qui change entre deux états du site. `old`/`new` : documents (`None` : absent) ;
/// `list` : fichiers changés (chemin, nature) ; textes des fichiers de chaque côté.
pub fn summarize(
    old: Option<&Site>,
    new: Option<&Site>,
    list: &[(String, String)],
    old_text: &dyn Fn(&str) -> Option<String>,
    new_text: &dyn Fn(&str) -> Option<String>,
) -> VersionSummary {
    let empty = empty_site();
    let old = old.unwrap_or(&empty);
    let new = new.unwrap_or(&empty);
    let mut groups = Vec::new();
    let mut styled = HashMap::new();
    let mut style_groups = Vec::new();
    styles(old, new, &mut styled, &mut style_groups);
    trees(old, new, &styled, &mut groups);
    groups.extend(style_groups);
    let mut rest = Vec::new();
    files(new, old, list, old_text, new_text, &mut rest);
    // Contenus et médias après les styles ; réglages du site, puis autres fichiers à la fin.
    let (other, before): (Vec<_>, Vec<_>) = rest.into_iter().partition(|g| g.kind == "other");
    groups.extend(before);
    site(old, new, &mut groups);
    groups.extend(other);
    VersionSummary { groups }
}

fn empty_site() -> Site {
    Site::new("", "fr")
}

#[cfg(test)]
mod tests {
    use super::*;
    use revel_model::{Attr, Page, StyleItem, StyleRule, Stylesheet, TextStyle};

    fn page(id: &str, path: &str) -> Page {
        serde_json::from_value(serde_json::json!({ "id": id, "path": path })).unwrap()
    }

    fn el(id: &str, tag: &str, attrs: Vec<(&str, &str)>, children: Vec<Node>) -> Node {
        Node::Element {
            id: Some(id.into()),
            tag: tag.into(),
            attrs: attrs
                .into_iter()
                .map(|(n, v)| Attr {
                    name: n.into(),
                    value: Some(v.into()),
                    when: None,
                })
                .collect(),
            children,
        }
    }

    fn txt(t: &str) -> Node {
        Node::Text { text: t.into() }
    }

    fn rule(sel: &str, media: Option<&str>, decls: &[(&str, &str)]) -> StyleItem {
        StyleItem::Rule(StyleRule {
            id: None,
            selector: sel.into(),
            media: media.map(str::to_string),
            decls: decls
                .iter()
                .map(|(p, v)| revel_model::Decl {
                    prop: p.to_string(),
                    value: v.to_string(),
                    important: false,
                })
                .collect(),
        })
    }

    fn site(title: &str, img: &str, size: &str, accent: &str) -> Site {
        let mut s = Site::new("Essai", "fr");
        let mut home = page("accueil", "/");
        home.body = vec![el(
            "s1",
            "section",
            vec![],
            vec![
                el("h1", "h1", vec![("class", "ts-titre")], vec![txt(title)]),
                el(
                    "i1",
                    "img",
                    vec![("src", img), ("class", "c-photo")],
                    vec![],
                ),
            ],
        )];
        s.pages.push(home);
        s.settings.text_styles.push(TextStyle {
            class: "ts-titre".into(),
            name: "Titre 1".into(),
        });
        s.stylesheet = Some(Stylesheet {
            items: vec![
                rule(":root", None, &[("--accent", accent)]),
                rule(".ts-titre", None, &[("font-size", size)]),
                rule(".c-photo", None, &[("width", "100%")]),
            ],
            ..Default::default()
        });
        s
    }

    fn keys(s: &VersionSummary, kind: &str) -> Vec<(String, String, Vec<String>)> {
        s.groups
            .iter()
            .find(|g| g.kind == kind)
            .map(|g| {
                g.items
                    .iter()
                    .map(|i| {
                        (
                            i.change.clone(),
                            i.name.clone(),
                            i.details.iter().map(|d| d.key.clone()).collect(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn resume_en_clair() {
        let a = site("Bonjour", "/media/a.jpg", "40px", "#2f45e0");
        let mut b = site("Bonsoir", "/media/b.jpg", "44px", "#1f3bd1");
        let mut services = page("services", "/services/");
        services.name = Some("Services".into());
        b.pages.push(services);
        // Apparence propre d'un calque : comptée dans sa page.
        if let Some(sheet) = b.stylesheet.as_mut() {
            sheet.items[2] = rule(".c-photo", None, &[("width", "50%")]);
        }
        let files = vec![
            ("site.revel.json".to_string(), "modified".to_string()),
            ("media/b.jpg".to_string(), "added".to_string()),
        ];
        let none = |_: &str| None;
        let s = summarize(Some(&a), Some(&b), &files, &none, &none);
        let pages = keys(&s, "pages");
        assert!(
            pages
                .iter()
                .any(|(c, n, _)| c == "added" && n == "Services")
        );
        let home = pages.iter().find(|(c, _, _)| c == "modified").unwrap();
        assert!(home.2.contains(&"version-sum-texts".to_string()));
        assert!(home.2.contains(&"version-sum-images".to_string()));
        assert!(home.2.contains(&"version-sum-look".to_string()));
        let styles = keys(&s, "styles");
        assert!(styles.iter().any(|(_, n, d)| n.contains("text-style")
            && n.ends_with("Titre 1")
            && d == &vec!["version-sum-value".to_string()]));
        assert!(styles.iter().any(|(_, n, d)| n.contains("color")
            && n.ends_with("accent")
            && d == &vec!["version-sum-color".to_string()]));
        // Règle d'un calque : pas dans « Autres styles ».
        assert!(!styles.iter().any(|(_, n, _)| n.contains("other-styles")));
        let media = keys(&s, "media");
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].0, "added");
        // Aucun changement : résumé vide.
        let same = summarize(Some(&a), Some(&a), &[], &none, &none);
        assert!(same.groups.is_empty());
    }

    #[test]
    fn contenus_par_entree() {
        let mut a = Site::new("Essai", "fr");
        a.collections.push(
            serde_json::from_value(serde_json::json!({
                "id": "projets", "folder": "content/projets"
            }))
            .unwrap(),
        );
        let files = vec![(
            "content/projets/atlas.md".to_string(),
            "modified".to_string(),
        )];
        let old = |_: &str| Some("---\ntitle: Atlas\nyear: 2024\n---\nTexte".to_string());
        let new = |_: &str| Some("---\ntitle: Atlas\nyear: 2025\n---\nTexte".to_string());
        let s = summarize(Some(&a), Some(&a), &files, &old, &new);
        let c = keys(&s, "content");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].1, "Atlas");
        assert!(c[0].2.contains(&"version-sum-fields".to_string()));
    }
}
