//! Fusion d'un autre site dans le site ouvert (D-206) : pages et composants choisis, avec ce
//! qu'ils utilisent (composants, styles de leurs classes, variables, animations et polices,
//! fichiers des médias). Sert aux imports de pages (site Revel, fichiers HTML lus comme un site),
//! aux imports de composant (site Revel, fichier de composant, fichier HTML) et à l'export d'un
//! composant (fusion dans un site vide).
//!
//! Conflits : un composant identique déjà présent est réutilisé, sinon le nouveau prend un autre
//! identifiant ; une classe dont les règles diffèrent dans le site ouvert est renommée (`-2`) dans
//! ce qui est importé ; une page dont l'adresse est prise reçoit `-2`. Les règles des balises
//! (`body`, `h1`…) restent celles du site ouvert. Les éléments reçoivent de nouveaux identifiants.

use crate::Command;
use crate::make::{free_component_id, free_page_path, refresh_ids};
use revel_model::ids::{child_lists_mut, node_id_mut};
use revel_model::{Collection, Component, Decl, Layout, Node, Page, Site, StyleItem, StyleRule};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Ce qui est importé.
#[derive(Debug, Clone, Default)]
pub struct Selection {
    /// Pages (identifiants dans le site source).
    pub pages: Vec<String>,
    /// Composants (identifiants dans le site source).
    pub components: Vec<String>,
    /// Composants utilisés par les pages et composants choisis, apportés s'ils manquent. Sinon
    /// une utilisation d'un composant absent du site ouvert est remplacée par son contenu.
    pub uses: bool,
    /// Styles de leurs classes, variables, animations et polices.
    pub styles: bool,
    /// Fichiers des médias, copiés dans les médias du site ouvert.
    pub media: bool,
    /// Collections du CMS (identifiants dans le site source), avec leurs contenus et le gabarit
    /// de leurs pages (D-218).
    pub collections: Vec<String>,
    /// Avec `uses`, les collections que lisent les pages, composants et gabarits apportés
    /// viennent aussi (import d'un site ; pas d'export de composants, qui n'a pas de contenus).
    pub cms: bool,
    /// Dossiers déjà présents sur le disque du site ouvert : une collection importée n'y écrit
    /// pas (son dossier prend `_2`).
    pub taken_folders: BTreeSet<String>,
}

/// Collection apportée par un import (D-218).
#[derive(Debug, Clone)]
pub struct CollectionIn {
    /// Réglages dans le site ouvert (identifiant, dossier, adresse et gabarit éventuellement
    /// renommés).
    pub def: Collection,
    /// Identifiant et dossier dans le site source (contenus à copier).
    pub from_id: String,
    pub from_folder: String,
    /// Description de la collection dans `.pages.yml` de la source (libellé, champs, nom des
    /// fichiers, tableau…), lue par le cœur.
    pub config: serde_json::Value,
}

/// Résultat d'une fusion : éléments à ajouter au site ouvert.
#[derive(Debug, Clone, Default)]
pub struct Merge {
    pub pages: Vec<Page>,
    pub components: Vec<Component>,
    /// Composants identiques déjà présents, réutilisés.
    pub reused: usize,
    /// Règles et blocs ajoutés à la feuille de style.
    pub styles: Vec<StyleItem>,
    /// Variables ajoutées à `:root` (requête média éventuelle : mode sombre).
    pub vars: Vec<(Option<String>, Decl)>,
    /// Fichiers des médias : adresse dans le site source → adresse dans le site ouvert.
    pub media: BTreeMap<String, String>,
    /// Classes renommées (avant, après).
    pub renamed: Vec<(String, String)>,
    /// Collections apportées et gabarits de leurs pages (D-218).
    pub collections: Vec<CollectionIn>,
    pub layouts: Vec<Layout>,
}

impl Selection {
    /// Tout ce que la sélection utilise (composants, styles, médias) ou rien.
    pub fn all(pages: Vec<String>, components: Vec<String>, bring: bool) -> Self {
        Self {
            pages,
            components,
            uses: bring,
            styles: bring,
            media: bring,
            ..Default::default()
        }
    }
}

impl Merge {
    /// Rien à ajouter.
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
            && self.collections.is_empty()
            && self.components.is_empty()
            && self.styles.is_empty()
            && self.vars.is_empty()
    }
}

/// Classes d'un sélecteur (`.a:hover .b > p` → `a`, `b`).
pub fn selector_classes(sel: &str) -> Vec<String> {
    let b = sel.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'.' {
            let start = i + 1;
            let mut j = start;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'-' || b[j] == b'_') {
                j += 1;
            }
            if j > start && !b[start].is_ascii_digit() {
                out.push(sel[start..j].to_string());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// Parties d'un sélecteur multiple (virgules hors parenthèses : `:is(.a, .b)` reste entier).
fn split_selector(sel: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in sel.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(sel[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(sel[start..].trim());
    out.retain(|p| !p.is_empty());
    out
}

/// Remplace la classe `from` par `to` dans un sélecteur (jetons entiers seulement).
fn rename_in_selector(sel: &str, from: &str, to: &str) -> String {
    let mut out = String::with_capacity(sel.len());
    let b = sel.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'.' {
            let start = i + 1;
            let mut j = start;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'-' || b[j] == b'_') {
                j += 1;
            }
            out.push('.');
            out.push_str(if &sel[start..j] == from {
                to
            } else {
                &sel[start..j]
            });
            i = j;
        } else {
            let c = sel[i..].chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// Classe d'état ajoutée par une interaction (`is-open`, `has-x`) : pas une classe à part.
fn is_state(c: &str) -> bool {
    c.starts_with("is-") || c.starts_with("has-") || c.starts_with("w--")
}

/// Visite mutable de tous les nœuds d'un arbre.
fn each_mut(nodes: &mut [Node], f: &mut dyn FnMut(&mut Node)) {
    for n in nodes {
        f(n);
        for list in child_lists_mut(n) {
            each_mut(list, f);
        }
    }
}

/// Classes portées par les éléments d'un arbre.
fn classes_in(nodes: &[Node], out: &mut BTreeSet<String>) {
    revel_model::ids::walk(nodes, &mut |n| match n {
        Node::Element { attrs, .. } | Node::Use { attrs, .. } => {
            for a in attrs.iter().filter(|a| a.name == "class") {
                for c in a.value.as_deref().unwrap_or("").split_whitespace() {
                    if !c.contains("{{") {
                        out.insert(c.to_string());
                    }
                }
            }
        }
        // Image optimisée : classe de son raccourci (texte) et classes calculées (D-223).
        Node::Image(img) => {
            for c in crate::canvas::image_class(img)
                .unwrap_or_default()
                .split_whitespace()
            {
                if !c.contains('{') && !c.contains('}') && !c.contains('%') {
                    out.insert(c.to_string());
                }
            }
        }
        _ => {}
    });
}

/// Renomme une classe partout dans un arbre (attribut `class`, image, références des
/// interactions `.classe` dans les attributs `data-revel-*`).
fn rename_class_in(nodes: &mut [Node], from: &str, to: &str) {
    let swap = |v: &str| -> String {
        v.split(' ')
            .map(|c| if c == from { to } else { c })
            .collect::<Vec<_>>()
            .join(" ")
    };
    each_mut(nodes, &mut |n| match n {
        Node::Element { attrs, .. } | Node::Use { attrs, .. } => {
            for a in attrs.iter_mut() {
                let Some(v) = a.value.as_mut() else { continue };
                if a.name == "class" {
                    *v = swap(v);
                } else if a.name.starts_with("data-revel") && v.contains(&format!(".{from}")) {
                    *v = rename_in_selector(v, from, to);
                }
            }
        }
        Node::Image(img) => {
            if let Some(c) = img.class.as_mut() {
                *c = swap(c);
            }
            for a in img.attrs.iter_mut() {
                let Some(v) = a.value.as_mut() else { continue };
                if a.name == "class" {
                    *v = swap(v);
                } else if a.name.starts_with("data-revel") && v.contains(&format!(".{from}")) {
                    *v = rename_in_selector(v, from, to);
                }
            }
        }
        _ => {}
    });
}

/// Remplace les adresses des médias dans un arbre (attributs, images) : correspondance exacte
/// ou dans une liste (`srcset`, `url(…)` d'un style écrit dans l'élément).
fn swap_urls(text: &str, map: &BTreeMap<String, String>) -> Option<String> {
    let mut out = text.to_string();
    let mut changed = false;
    // Les plus longues d'abord (`/media/a.jpg.webp` avant `/media/a.jpg`).
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_by_key(|k| std::cmp::Reverse(k.len()));
    for k in keys {
        if out.contains(k.as_str()) {
            out = out.replace(k.as_str(), &map[k]);
            changed = true;
        }
    }
    changed.then_some(out)
}

fn urls_in_tree(nodes: &mut [Node], map: &BTreeMap<String, String>) {
    each_mut(nodes, &mut |n| match n {
        Node::Element { .. } | Node::Use { .. } => {
            if let Node::Use { args, .. } = n {
                for v in args.values_mut() {
                    if let Some(s) = swap_urls(v, map) {
                        *v = s;
                    }
                }
            }
            let (Node::Element { attrs, .. } | Node::Use { attrs, .. }) = n else {
                return;
            };
            for a in attrs.iter_mut() {
                if let Some(v) = a.value.as_mut()
                    && let Some(s) = swap_urls(v, map)
                {
                    *v = s;
                }
            }
        }
        Node::Image(img) => {
            if let Some(s) = swap_urls(&img.src, map) {
                img.src = s;
            }
            for a in img.attrs.iter_mut() {
                if let Some(v) = a.value.as_mut()
                    && let Some(s) = swap_urls(v, map)
                {
                    *v = s;
                }
            }
        }
        _ => {}
    });
}

/// Adresses de fichiers locaux dans un texte (`/dossier/fichier.ext`), pour les médias.
fn local_urls(text: &str, out: &mut BTreeSet<String>) {
    for part in text.split(|c: char| c.is_whitespace() || "\"'(),".contains(c)) {
        let p = part.trim();
        if p.starts_with('/')
            && !p.starts_with("//")
            && p.rsplit('/').next().is_some_and(|f| f.contains('.'))
            && !p.contains("{{")
        {
            out.insert(p.split(['?', '#']).next().unwrap_or(p).to_string());
        }
    }
}

fn urls_of_tree(nodes: &[Node], out: &mut BTreeSet<String>) {
    revel_model::ids::walk(nodes, &mut |n| match n {
        Node::Element { attrs, .. } | Node::Use { attrs, .. } => {
            if let Node::Use { args, .. } = n {
                for v in args.values() {
                    local_urls(v, out);
                }
            }
            for a in attrs {
                if let Some(v) = &a.value {
                    local_urls(v, out);
                }
            }
        }
        Node::Image(img) => {
            local_urls(&img.src, out);
            for v in img.attrs.iter().filter_map(|a| a.value.as_deref()) {
                local_urls(v, out);
            }
        }
        _ => {}
    });
}

/// Noms de variables CSS lus par une valeur (`var(--x)`).
fn vars_in(value: &str, out: &mut BTreeSet<String>) {
    let mut rest = value;
    while let Some(i) = rest.find("var(--") {
        let s = &rest[i + 4..];
        let end = s
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(s.len());
        out.insert(s[..end].to_string());
        rest = &s[end..];
    }
}

fn rules(site: &Site) -> Vec<&StyleRule> {
    site.style_rules().collect()
}

/// Empreinte d'une règle (sélecteur, média, déclarations) pour comparer deux sites.
fn print(r: &StyleRule) -> String {
    let d: Vec<String> = r
        .decls
        .iter()
        .map(|d| {
            format!(
                "{}:{}{}",
                d.prop,
                d.value.trim(),
                if d.important { "!" } else { "" }
            )
        })
        .collect();
    format!(
        "{}@{}{{{}}}",
        r.selector,
        r.media.as_deref().unwrap_or(""),
        d.join(";")
    )
}

/// Contenu comparable d'un composant (sans les identifiants des nœuds).
fn body_print(nodes: &[Node]) -> String {
    let mut v = nodes.to_vec();
    each_mut(&mut v, &mut |n| {
        if let Some(id) = node_id_mut(n) {
            *id = None;
        }
    });
    serde_json::to_string(&v).unwrap_or_default()
}

/// Collections lues par un texte (`collections.pieces`, `entry("pieces", …)`).
fn collections_in_text(text: &str, out: &mut BTreeSet<String>) {
    let ident = |rest: &str| -> String {
        rest.chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect()
    };
    for (i, _) in text.match_indices("collections.") {
        let id = ident(&text[i + 12..]);
        if !id.is_empty() {
            out.insert(id);
        }
    }
    for q in ['"', '\''] {
        let pat = format!("entry({q}");
        for (i, _) in text.match_indices(&pat) {
            let rest = &text[i + pat.len()..];
            if let Some(end) = rest.find(q) {
                out.insert(rest[..end].to_string());
            }
        }
    }
}

/// Collections lues par des nœuds (expressions, attributs, arguments).
fn collections_in(nodes: &[Node], out: &mut BTreeSet<String>) {
    let v = serde_json::to_value(nodes).unwrap_or_default();
    strings_of(&v, &mut |t| collections_in_text(t, out));
}

fn strings_of(v: &serde_json::Value, f: &mut dyn FnMut(&str)) {
    match v {
        serde_json::Value::String(t) => f(t),
        serde_json::Value::Array(l) => l.iter().for_each(|x| strings_of(x, f)),
        serde_json::Value::Object(o) => o.values().for_each(|x| strings_of(x, f)),
        _ => {}
    }
}

fn strings_mut(v: &mut serde_json::Value, f: &mut dyn FnMut(&str) -> Option<String>) {
    match v {
        serde_json::Value::String(t) => {
            if let Some(n) = f(t) {
                *t = n;
            }
        }
        serde_json::Value::Array(l) => l.iter_mut().for_each(|x| strings_mut(x, f)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|x| strings_mut(x, f)),
        _ => {}
    }
}

/// Collection renommée dans un texte (`collections.a` → `collections.b`, `entry("a"`).
fn rename_collection_text(text: &str, from: &str, to: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    let mut rest = text;
    let dotted = format!("collections.{from}");
    while let Some(i) = rest.find(&dotted) {
        let after = &rest[i + dotted.len()..];
        let boundary = !after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        out.push_str(&rest[..i]);
        if boundary {
            out.push_str(&format!("collections.{to}"));
            changed = true;
        } else {
            out.push_str(&dotted);
        }
        rest = after;
    }
    out.push_str(rest);
    for q in ['"', '\''] {
        let a = format!("entry({q}{from}{q}");
        if out.contains(&a) {
            out = out.replace(&a, &format!("entry({q}{to}{q}"));
            changed = true;
        }
    }
    changed.then_some(out)
}

fn rename_collection_in(nodes: &mut Vec<Node>, from: &str, to: &str) {
    let Ok(mut v) = serde_json::to_value(&*nodes) else {
        return;
    };
    strings_mut(&mut v, &mut |t| rename_collection_text(t, from, to));
    if let Ok(n) = serde_json::from_value(v) {
        *nodes = n;
    }
}

/// Composants utilisés par un arbre, directement ou non (dans le site source).
fn used_components(source: &Site, nodes: &[Node], out: &mut BTreeSet<String>) {
    let mut todo = Vec::new();
    revel_model::ids::walk(nodes, &mut |n| {
        if let Node::Use { component, .. } = n {
            todo.push(component.clone());
        }
    });
    while let Some(c) = todo.pop() {
        if !out.insert(c.clone()) {
            continue;
        }
        if let Some(comp) = source.component(&c) {
            revel_model::ids::walk(&comp.body, &mut |n| {
                if let Node::Use { component, .. } = n {
                    todo.push(component.clone());
                }
            });
        }
    }
}

/// Remplace les utilisations des composants absents du site ouvert par leur contenu (valeurs
/// des propriétés écrites dedans), pour un import sans « ce qu'ils utilisent ».
fn inline_missing(nodes: &mut Vec<Node>, source: &Site, target: &Site, depth: usize) {
    if depth > 16 {
        return;
    }
    let mut out = Vec::with_capacity(nodes.len());
    for mut n in std::mem::take(nodes) {
        if let Node::Use {
            component,
            args,
            variant,
            attrs,
            children,
            ..
        } = &n
            && target.component(component).is_none()
            && let Some(c) = source.component(component)
        {
            let mut body = crate::make::expanded_use(c, args, variant.as_deref(), attrs, children);
            inline_missing(&mut body, source, target, depth + 1);
            out.extend(body);
            continue;
        }
        for list in child_lists_mut(&mut n) {
            inline_missing(list, source, target, depth);
        }
        out.push(n);
    }
    *nodes = out;
}

/// Fusionne la sélection de `source` dans `target`. `place` donne l'adresse dans le site ouvert
/// d'un fichier local du site source (`None` : pas un média, laissé tel quel).
pub fn merge(
    target: &Site,
    source: &Site,
    sel: &Selection,
    place: &mut dyn FnMut(&str) -> Option<String>,
) -> Merge {
    let mut m = Merge::default();
    // Site de travail : ce qui est ajouté y entre au fur et à mesure (adresses et identifiants
    // libres calculés avec lui).
    let mut work = target.clone();
    let mut taken = work.node_ids();
    for i in source.node_ids() {
        taken.insert(i);
    }

    // Pages et composants choisis, tels quels.
    let mut pages: Vec<Page> = sel
        .pages
        .iter()
        .filter_map(|id| source.pages.iter().find(|p| &p.id == id).cloned())
        .collect();
    // Collections (D-218) : choisies, et avec « ce qu'elles utilisent » celles que lisent les
    // pages, les composants et les gabarits apportés ; gabarits de leurs pages (et leurs parents).
    let mut cols: BTreeSet<String> = sel
        .collections
        .iter()
        .filter(|id| {
            source
                .collections
                .iter()
                .any(|c| &c.id == *id && c.source.is_folder())
        })
        .cloned()
        .collect();
    let mut lay_ids: Vec<String> = Vec::new();
    loop {
        let mut more = BTreeSet::new();
        if sel.uses && sel.cms {
            for p in &pages {
                collections_in(&p.body, &mut more);
            }
            for c in &sel.components {
                if let Some(comp) = source.component(c) {
                    collections_in(&comp.body, &mut more);
                }
            }
            for l in &lay_ids {
                if let Some(x) = source.layouts.iter().find(|x| &x.id == l) {
                    collections_in(&x.body, &mut more);
                }
            }
        }
        let before = (cols.len(), lay_ids.len());
        for id in more {
            if source
                .collections
                .iter()
                .any(|c| c.id == id && c.source.is_folder())
            {
                cols.insert(id);
            }
        }
        for c in source.collections.iter().filter(|c| cols.contains(&c.id)) {
            let mut l = c.layout.clone();
            while let Some(id) = l {
                if lay_ids.contains(&id) {
                    break;
                }
                let x = source.layouts.iter().find(|x| x.id == id);
                lay_ids.push(id);
                l = x.and_then(|x| x.parent.clone());
            }
        }
        if (cols.len(), lay_ids.len()) == before {
            break;
        }
    }
    let mut layouts: Vec<Layout> = lay_ids
        .iter()
        .filter_map(|id| source.layouts.iter().find(|x| &x.id == id).cloned())
        .collect();

    let mut wanted: BTreeSet<String> = sel.components.iter().cloned().collect();
    if sel.uses {
        let mut extra = BTreeSet::new();
        for p in &pages {
            used_components(source, &p.body, &mut extra);
        }
        for l in &layouts {
            used_components(source, &l.body, &mut extra);
        }
        for c in &sel.components {
            if let Some(comp) = source.component(c) {
                used_components(source, &comp.body, &mut extra);
            }
        }
        wanted.extend(extra);
    } else {
        for p in &mut pages {
            inline_missing(&mut p.body, source, target, 0);
        }
        for l in &mut layouts {
            inline_missing(&mut l.body, source, target, 0);
        }
    }
    let mut comps: Vec<Component> = source
        .components
        .iter()
        .filter(|c| wanted.contains(&c.id))
        .cloned()
        .collect();
    if !sel.uses {
        for c in &mut comps {
            inline_missing(&mut c.body, source, target, 0);
        }
    }

    // Composants : identique présent → réutilisé ; sinon nouvel identifiant si pris.
    let mut comp_ids: BTreeMap<String, String> = BTreeMap::new();
    let mut keep: Vec<Component> = Vec::new();
    for c in comps {
        match work.component(&c.id) {
            Some(t) if body_print(&t.body) == body_print(&c.body) && t.props == c.props => {
                m.reused += 1;
            }
            Some(_) => {
                let id = free_component_id(&work, &c.id);
                comp_ids.insert(c.id.clone(), id.clone());
                let mut c2 = c;
                c2.id = id;
                work.components.push(c2.clone());
                keep.push(c2);
            }
            None => {
                work.components.push(c.clone());
                keep.push(c);
            }
        }
    }
    let retarget = |nodes: &mut Vec<Node>| {
        each_mut(nodes, &mut |n| {
            if let Node::Use { component, .. } = n
                && let Some(to) = comp_ids.get(component)
            {
                *component = to.clone();
            }
        });
    };
    for c in &mut keep {
        retarget(&mut c.body);
    }
    for p in &mut pages {
        retarget(&mut p.body);
    }
    for l in &mut layouts {
        retarget(&mut l.body);
    }

    // Collections : identifiant, dossier et adresse des pages libres dans le site ouvert.
    let mut col_map: BTreeMap<String, String> = BTreeMap::new();
    for c in source.collections.iter().filter(|c| cols.contains(&c.id)) {
        let mut def = c.clone();
        let taken_id = |id: &str| work.collections.iter().any(|x| x.id == id);
        if taken_id(&def.id) {
            let mut n = 2;
            while taken_id(&format!("{}_{n}", c.id)) {
                n += 1;
            }
            def.id = format!("{}_{n}", c.id);
        }
        let folder_taken = |f: &str| {
            let f = f.trim_matches('/');
            sel.taken_folders.contains(f)
                || work
                    .collections
                    .iter()
                    .any(|x| x.folder.trim_matches('/') == f)
        };
        if def.id != c.id || folder_taken(&def.folder) {
            let base = c.folder.trim_matches('/');
            let (parent, last) = base.rsplit_once('/').unwrap_or(("", base));
            let mut n = 2;
            let mut f = String::new();
            for k in n.. {
                n = k;
                let name = format!("{last}_{n}");
                f = if parent.is_empty() {
                    name
                } else {
                    format!("{parent}/{name}")
                };
                if !folder_taken(&f) {
                    break;
                }
            }
            def.folder = f;
        }
        if let Some(path) = def.path.clone() {
            // Partie fixe de l'adresse (`/pieces/`) déjà prise : `/pieces-2/`.
            let fixed = path.split("{{").next().unwrap_or("").to_string();
            let busy = |prefix: &str| {
                !prefix.trim_matches('/').is_empty()
                    && (work
                        .pages
                        .iter()
                        .any(|p| p.path.starts_with(prefix) && p.path != prefix)
                        || work.collections.iter().any(|x| {
                            x.path
                                .as_deref()
                                .is_some_and(|q| q.split("{{").next() == Some(prefix))
                        }))
            };
            if busy(&fixed) {
                let t = fixed.trim_end_matches('/');
                let mut n = 2;
                while busy(&format!("{t}-{n}/")) {
                    n += 1;
                }
                def.path = Some(path.replacen(&fixed, &format!("{t}-{n}/"), 1));
            }
        }
        if def.id != c.id {
            col_map.insert(c.id.clone(), def.id.clone());
        }
        work.collections.push(def.clone());
        m.collections.push(CollectionIn {
            def,
            from_id: c.id.clone(),
            from_folder: c.folder.clone(),
            config: serde_json::Value::Null,
        });
    }
    // Références aux collections renommées, dans les gabarits apportés avant de les comparer : un
    // gabarit qui lit `pieces_2` n'est pas celui du site ouvert qui lit `pieces`.
    for (from, to) in &col_map {
        for l in &mut layouts {
            rename_collection_in(&mut l.body, from, to);
        }
    }
    // Gabarits : identique présent → réutilisé ; même identifiant, contenu différent → `-2`.
    let mut lay_map: BTreeMap<String, String> = BTreeMap::new();
    let mut new_layouts: Vec<Layout> = Vec::new();
    for l in layouts {
        match work.layouts.iter().find(|x| x.id == l.id) {
            Some(t) if body_print(&t.body) == body_print(&l.body) && t.props == l.props => {}
            Some(_) => {
                let mut n = 2;
                let mut id = format!("{}-{n}", l.id);
                while work.layouts.iter().any(|x| x.id == id) {
                    n += 1;
                    id = format!("{}-{n}", l.id);
                }
                lay_map.insert(l.id.clone(), id.clone());
                let mut l2 = l;
                l2.id = id;
                work.layouts.push(l2.clone());
                new_layouts.push(l2);
            }
            None => {
                work.layouts.push(l.clone());
                new_layouts.push(l);
            }
        }
    }
    for l in &mut new_layouts {
        if let Some(p) = l.parent.as_ref().and_then(|p| lay_map.get(p)) {
            l.parent = Some(p.clone());
        }
    }

    // Gabarit des pages de chaque collection : celui retenu.
    for c in &mut m.collections {
        if let Some(l) = c.def.layout.as_ref().and_then(|l| lay_map.get(l)) {
            c.def.layout = Some(l.clone());
            if let Some(w) = work.collections.iter_mut().find(|x| x.id == c.def.id) {
                w.layout = c.def.layout.clone();
            }
        }
    }
    for (from, to) in &col_map {
        for p in &mut pages {
            rename_collection_in(&mut p.body, from, to);
        }
        for c in &mut keep {
            rename_collection_in(&mut c.body, from, to);
        }
    }

    // Styles : règles des classes portées par ce qui est importé.
    let mut used = BTreeSet::new();
    for p in &pages {
        classes_in(&p.body, &mut used);
    }
    for c in &keep {
        classes_in(&c.body, &mut used);
    }
    for l in &new_layouts {
        classes_in(&l.body, &mut used);
    }
    let src_rules = rules(source);
    let tgt_rules = rules(target);
    // Partie d'un sélecteur qui vise ce qui est importé : ses classes y sont toutes (ou sont des
    // états) ; un sélecteur multiple ne garde que ces parties.
    let wanted = |part: &str| -> bool {
        let cs = selector_classes(part);
        cs.iter().any(|c| used.contains(c)) && cs.iter().all(|c| used.contains(c) || is_state(c))
    };
    let relevant = |r: &StyleRule| -> Option<StyleRule> {
        let parts: Vec<&str> = split_selector(&r.selector)
            .into_iter()
            .filter(|p| wanted(p))
            .collect();
        (!parts.is_empty()).then(|| StyleRule {
            selector: parts.join(", "),
            ..r.clone()
        })
    };
    let mut copied: Vec<StyleRule> = Vec::new();
    if sel.styles {
        copied = src_rules.iter().filter_map(|r| relevant(r)).collect();
        // Classe en conflit : règles différentes dans le site ouvert → renommée.
        let mut tgt_classes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for r in &tgt_rules {
            for c in selector_classes(&r.selector) {
                tgt_classes.entry(c).or_default().insert(print(r));
            }
        }
        let mut all_classes: HashSet<String> = tgt_classes.keys().cloned().collect();
        for r in &src_rules {
            all_classes.extend(selector_classes(&r.selector));
        }
        let mut renames: Vec<(String, String)> = Vec::new();
        for c in &used {
            let Some(theirs) = tgt_classes.get(c) else {
                continue;
            };
            let ours: BTreeSet<String> = copied
                .iter()
                .filter(|r| selector_classes(&r.selector).contains(c))
                .map(print)
                .collect();
            if ours.is_empty() || ours.is_subset(theirs) {
                continue;
            }
            let mut n = 2;
            let mut to = format!("{c}-{n}");
            while all_classes.contains(&to) {
                n += 1;
                to = format!("{c}-{n}");
            }
            all_classes.insert(to.clone());
            renames.push((c.clone(), to));
        }
        for (from, to) in &renames {
            for r in &mut copied {
                r.selector = rename_in_selector(&r.selector, from, to);
            }
            for p in &mut pages {
                rename_class_in(&mut p.body, from, to);
            }
            for c in &mut keep {
                rename_class_in(&mut c.body, from, to);
            }
            for l in &mut new_layouts {
                rename_class_in(&mut l.body, from, to);
            }
        }
        m.renamed = renames;
        // Règles déjà présentes à l'identique : pas recopiées.
        let present: HashSet<String> = tgt_rules.iter().map(|r| print(r)).collect();
        copied.retain(|r| !present.contains(&print(r)));
    }

    // Variables, animations et polices lues par les règles copiées.
    if sel.styles {
        let mut vars = BTreeSet::new();
        for r in &copied {
            for d in &r.decls {
                vars_in(&d.value, &mut vars);
            }
        }
        revel_model::ids::walk(
            &pages
                .iter()
                .flat_map(|p| p.body.clone())
                .collect::<Vec<_>>(),
            &mut |n| {
                if let Node::Element { attrs, .. } = n {
                    for a in attrs.iter().filter(|a| a.name == "style") {
                        vars_in(a.value.as_deref().unwrap_or(""), &mut vars);
                    }
                }
            },
        );
        let root_of = |s: &Site| -> Vec<(Option<String>, Decl)> {
            s.style_rules()
                .filter(|r| r.selector.trim() == ":root")
                .flat_map(|r| {
                    r.decls
                        .iter()
                        .map(|d| (r.media.clone(), d.clone()))
                        .collect::<Vec<_>>()
                })
                .collect()
        };
        let src_root = root_of(source);
        let tgt_root = root_of(target);
        let mut todo: Vec<String> = vars.into_iter().collect();
        let mut seen = BTreeSet::new();
        while let Some(v) = todo.pop() {
            if !seen.insert(v.clone()) || tgt_root.iter().any(|(_, d)| d.prop == v) {
                continue;
            }
            for (media, d) in src_root.iter().filter(|(_, d)| d.prop == v) {
                let mut more = BTreeSet::new();
                vars_in(&d.value, &mut more);
                todo.extend(more);
                m.vars.push((media.clone(), d.clone()));
            }
        }
        // `@keyframes` des animations et `@font-face` des familles, absents du site ouvert.
        let mut names = BTreeSet::new();
        let mut families = BTreeSet::new();
        for r in &copied {
            for d in &r.decls {
                if d.prop == "animation" || d.prop == "animation-name" {
                    for w in d.value.split([' ', ',']) {
                        names.insert(w.trim().to_string());
                    }
                }
                if d.prop == "font-family" || d.prop == "font" {
                    for w in d.value.split(',') {
                        families.insert(w.trim().trim_matches(['"', '\'']).to_ascii_lowercase());
                    }
                }
            }
        }
        let raws = |s: &Site| -> Vec<String> {
            s.stylesheet
                .as_ref()
                .map(|st| {
                    st.items
                        .iter()
                        .filter_map(|i| match i {
                            StyleItem::Raw { css } => Some(css.clone()),
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let tgt_raw = raws(target).join("\n").to_ascii_lowercase();
        for css in raws(source) {
            let l = css.to_ascii_lowercase();
            let anim = l.trim_start().starts_with("@keyframes")
                && names.iter().any(|n| {
                    !n.is_empty() && l.contains(&format!("@keyframes {}", n.to_ascii_lowercase()))
                });
            let font = l.trim_start().starts_with("@font-face")
                && families
                    .iter()
                    .any(|f| !f.is_empty() && l.contains(f.as_str()));
            if (anim || font) && !tgt_raw.contains(&l) {
                m.styles.push(StyleItem::Raw { css });
            }
        }
    }
    for mut r in copied {
        r.id = Some(revel_model::ids::fresh(&taken));
        taken.insert(r.id.clone().unwrap_or_default());
        m.styles.push(StyleItem::Rule(r));
    }

    // Médias : fichiers locaux lus par ce qui est importé (et par les styles copiés).
    if sel.media {
        let mut urls = BTreeSet::new();
        for p in &pages {
            urls_of_tree(&p.body, &mut urls);
            for v in p.props.values() {
                if let Some(s) = v.as_str() {
                    local_urls(s, &mut urls);
                }
            }
        }
        for l in &new_layouts {
            urls_of_tree(&l.body, &mut urls);
        }
        for c in &keep {
            urls_of_tree(&c.body, &mut urls);
            for p in &c.props {
                if let Some(s) = p.default.as_ref().and_then(|v| v.as_str()) {
                    local_urls(s, &mut urls);
                }
            }
        }
        for i in &m.styles {
            match i {
                StyleItem::Rule(r) => {
                    for d in &r.decls {
                        local_urls(&d.value, &mut urls);
                    }
                }
                StyleItem::Raw { css } => local_urls(css, &mut urls),
                _ => {}
            }
        }
        for u in urls {
            if let Some(to) = place(&u) {
                m.media.insert(u, to);
            }
        }
        let map: BTreeMap<String, String> = m
            .media
            .iter()
            .filter(|(a, b)| a != b)
            .map(|(a, b)| (a.clone(), b.clone()))
            .collect();
        if !map.is_empty() {
            for p in &mut pages {
                urls_in_tree(&mut p.body, &map);
                for v in p.props.values_mut() {
                    if let Some(s) = v.as_str().and_then(|s| swap_urls(s, &map)) {
                        *v = serde_json::Value::String(s);
                    }
                }
            }
            for l in &mut new_layouts {
                urls_in_tree(&mut l.body, &map);
            }
            for c in &mut keep {
                urls_in_tree(&mut c.body, &map);
                for p in &mut c.props {
                    if let Some(s) = p
                        .default
                        .as_ref()
                        .and_then(|v| v.as_str())
                        .and_then(|s| swap_urls(s, &map))
                    {
                        p.default = Some(serde_json::Value::String(s));
                    }
                }
            }
            for i in &mut m.styles {
                match i {
                    StyleItem::Rule(r) => {
                        for d in &mut r.decls {
                            if let Some(s) = swap_urls(&d.value, &map) {
                                d.value = s;
                            }
                        }
                    }
                    StyleItem::Raw { css } => {
                        if let Some(s) = swap_urls(css, &map) {
                            *css = s;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // Nouveaux identifiants des éléments ; pages à des adresses libres.
    for c in &mut keep {
        for n in c.body.iter_mut() {
            refresh_ids(n, &mut taken);
        }
    }
    for l in &mut new_layouts {
        for n in l.body.iter_mut() {
            refresh_ids(n, &mut taken);
        }
    }
    m.layouts = new_layouts;
    let layout = crate::make::usual_layout(&work);
    for mut p in pages {
        for n in p.body.iter_mut() {
            refresh_ids(n, &mut taken);
        }
        let trimmed = p.path.trim_end_matches('/');
        let (folder, last) = trimmed.rsplit_once('/').unwrap_or(("", trimmed));
        // Page d'accueil importée : nommée d'après son nom ou son titre.
        let slug = match last {
            "" => {
                let title = p
                    .name
                    .clone()
                    .or_else(|| {
                        p.props
                            .get("seo")
                            .and_then(|s| s.get("title"))
                            .or_else(|| p.props.get("title"))
                            .and_then(|t| t.as_str())
                            .filter(|t| !t.contains("{{"))
                            .map(str::to_string)
                    })
                    .unwrap_or_default();
                match revel_model::slugify(&title) {
                    s if s.is_empty() => revel_model::slugify(&p.id),
                    s => s,
                }
            }
            l => l.to_string(),
        };
        p.path = free_page_path(&work, folder, &slug);
        p.id = crate::make::free_page_id(&work, &p.id);
        if let Some(l) = p.layout.as_ref().and_then(|l| lay_map.get(l)) {
            p.layout = Some(l.clone());
        }
        if p.layout
            .as_ref()
            .is_some_and(|l| !work.layouts.iter().any(|x| &x.id == l))
        {
            p.layout = layout.clone();
        }
        work.pages.push(p.clone());
        m.pages.push(p);
    }
    m.components = keep;
    m
}

/// Commandes qui ajoutent la fusion au site ouvert (une seule étape d'annulation).
pub fn commands(target: &Site, m: &Merge) -> Vec<Command> {
    let mut out: Vec<Command> = Vec::new();
    let mut cms: Vec<Command> = Vec::new();
    // Gabarits (parents d'abord), puis collections : leurs pages en ont besoin.
    let mut placed: BTreeSet<&str> = target.layouts.iter().map(|l| l.id.as_str()).collect();
    let mut todo: Vec<&Layout> = m.layouts.iter().collect();
    while !todo.is_empty() {
        let before = todo.len();
        todo.retain(|l| {
            let ready = l.parent.as_deref().is_none_or(|p| placed.contains(p));
            if ready {
                cms.push(Command::AddLayout {
                    layout: (*l).clone(),
                    index: None,
                });
                placed.insert(l.id.as_str());
            }
            !ready
        });
        if todo.len() == before {
            // Parent introuvable : ajoutés tels quels (la commande le refusera s'il manque).
            for l in todo.drain(..) {
                cms.push(Command::AddLayout {
                    layout: l.clone(),
                    index: None,
                });
            }
        }
    }
    for c in &m.collections {
        let text = |k: &str| {
            c.config
                .get(k)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string()
        };
        let label = match text("label") {
            l if l.is_empty() => c.def.id.clone(),
            l => l,
        };
        cms.push(Command::CreateCmsCollection {
            id: c.def.id.clone(),
            label,
            folder: c.def.folder.clone(),
            fields: c
                .config
                .get("fields")
                .cloned()
                .unwrap_or(serde_json::json!([])),
        });
        // Autres réglages de la source (nom des fichiers, tableau, tri…).
        if let Some(obj) = c.config.as_object() {
            let rest: serde_json::Map<String, serde_json::Value> = obj
                .iter()
                .filter(|(k, _)| {
                    !matches!(k.as_str(), "name" | "label" | "type" | "path" | "fields")
                })
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            if !rest.is_empty() {
                cms.push(Command::SetCmsCollection {
                    folder: c.def.folder.clone(),
                    patch: serde_json::Value::Object(rest),
                });
            }
        }
        cms.push(Command::SetCollectionDef {
            id: c.def.id.clone(),
            def: Box::new(c.def.clone()),
        });
    }
    for c in &m.components {
        out.push(Command::AddComponent {
            component: c.clone(),
            index: None,
        });
    }
    let mut n = target
        .stylesheet
        .as_ref()
        .map(|s| s.items.len())
        .unwrap_or(0);
    // Variables : dans la règle `:root` de même média, sinon dans une nouvelle.
    let mut taken = target.node_ids();
    let mut new_roots: Vec<(Option<String>, Vec<Decl>)> = Vec::new();
    for (media, d) in &m.vars {
        let rule = target
            .style_rules()
            .find(|r| r.selector.trim() == ":root" && r.media == *media)
            .and_then(|r| Some((r.id.clone()?, r.decls.len())));
        match rule {
            Some((id, len)) => {
                let extra = out
                    .iter()
                    .filter(|c| matches!(c, Command::InsertDecl { rule, .. } if *rule == id))
                    .count();
                out.push(Command::InsertDecl {
                    rule: id,
                    index: len + extra,
                    decl: d.clone(),
                });
            }
            None => match new_roots.iter_mut().find(|(m, _)| m == media) {
                Some((_, v)) => v.push(d.clone()),
                None => new_roots.push((media.clone(), vec![d.clone()])),
            },
        }
    }
    let mut items: Vec<StyleItem> = new_roots
        .into_iter()
        .map(|(media, decls)| {
            let id = revel_model::ids::fresh(&taken);
            taken.insert(id.clone());
            StyleItem::Rule(StyleRule {
                id: Some(id),
                selector: ":root".into(),
                media,
                decls,
            })
        })
        .collect();
    items.extend(m.styles.iter().cloned());
    // `@font-face` et `@keyframes` avant les règles.
    items.sort_by_key(|i| !matches!(i, StyleItem::Raw { .. }));
    for item in items {
        out.push(Command::InsertStyle { index: n, item });
        n += 1;
    }
    out.extend(cms);
    for p in &m.pages {
        out.push(Command::AddPage {
            page: p.clone(),
            index: None,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use revel_model::{Attr, Stylesheet};

    fn el(id: &str, tag: &str, class: &str, children: Vec<Node>) -> Node {
        Node::Element {
            id: Some(id.into()),
            tag: tag.into(),
            attrs: vec![Attr {
                name: "class".into(),
                value: Some(class.into()),
                when: None,
            }],
            children,
        }
    }

    fn rule(id: &str, sel: &str, decls: &[(&str, &str)]) -> StyleItem {
        StyleItem::Rule(StyleRule {
            id: Some(id.into()),
            selector: sel.into(),
            media: None,
            decls: decls
                .iter()
                .map(|(p, v)| Decl {
                    prop: p.to_string(),
                    value: v.to_string(),
                    important: false,
                })
                .collect(),
        })
    }

    fn page(id: &str, path: &str, body: Vec<Node>) -> Page {
        Page {
            id: id.into(),
            path: path.into(),
            layout: None,
            props: Default::default(),
            computed: Default::default(),
            body,
            draft: false,
            name: None,
            code: Default::default(),
        }
    }

    fn site(items: Vec<StyleItem>) -> Site {
        let mut s = Site::new("Essai", "fr");
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items,
        });
        s
    }

    fn collection(id: &str, folder: &str, path: &str, layout: &str) -> Collection {
        serde_json::from_value(serde_json::json!({
            "id": id, "folder": folder, "path": path, "layout": layout,
            "sort": { "field": "order" }
        }))
        .unwrap()
    }

    fn layout(id: &str, parent: Option<&str>, body: Vec<Node>) -> Layout {
        Layout {
            id: id.into(),
            parent: parent.map(str::to_string),
            props: Default::default(),
            fields: Vec::new(),
            body,
        }
    }

    fn each(id: &str, expr: &str) -> Node {
        Node::Each {
            id: Some(id.into()),
            expr: expr.into(),
            item: "e".into(),
            children: vec![Node::Out {
                expr: "e.data.title".into(),
            }],
            empty: Vec::new(),
        }
    }

    #[test]
    fn collections_importees_avec_leur_gabarit() {
        let mut src = site(Vec::new());
        src.layouts.push(layout("base", None, vec![Node::Slot]));
        src.layouts.push(layout(
            "piece",
            Some("base"),
            vec![el(
                "lp",
                "article",
                "piece",
                vec![each("ln", "collections.pieces | neighbor(page)")],
            )],
        ));
        src.collections.push(collection(
            "pieces",
            "content/pieces",
            "/pieces/{{ slug }}/",
            "piece",
        ));
        src.collections.push(collection(
            "notes",
            "content/notes",
            "/notes/{{ slug }}/",
            "base",
        ));
        src.pages.push(page(
            "travaux",
            "/travaux/",
            vec![
                each("e1", "collections.pieces"),
                Node::Out {
                    expr: "entry('pieces', 'a').data.title".into(),
                },
            ],
        ));
        // Site ouvert : même gabarit `base`, un autre `piece`, une collection `pieces` et un
        // dossier `content/pieces_2` déjà sur le disque.
        let mut dst = site(Vec::new());
        dst.layouts.push(layout("base", None, vec![Node::Slot]));
        dst.layouts.push(layout("piece", None, vec![Node::Slot]));
        dst.collections.push(collection(
            "pieces",
            "content/pieces",
            "/pieces/{{ slug }}/",
            "piece",
        ));
        let sel = Selection {
            pages: vec!["travaux".into()],
            uses: true,
            cms: true,
            taken_folders: ["content/pieces_2".to_string()].into(),
            ..Default::default()
        };
        let m = merge(&dst, &src, &sel, &mut |_| None);
        // Seule la collection lue vient ; renommée, dossier et adresse libres.
        assert_eq!(m.collections.len(), 1);
        let c = &m.collections[0];
        assert_eq!(
            (c.from_id.as_str(), c.def.id.as_str()),
            ("pieces", "pieces_2")
        );
        assert_eq!(c.def.folder, "content/pieces_3");
        assert_eq!(c.def.path.as_deref(), Some("/pieces-2/{{ slug }}/"));
        // `base` identique réutilisé ; `piece` différent renommé, parent gardé.
        assert_eq!(m.layouts.len(), 1);
        assert_eq!(m.layouts[0].id, "piece-2");
        assert_eq!(m.layouts[0].parent.as_deref(), Some("base"));
        assert_eq!(c.def.layout.as_deref(), Some("piece-2"));
        // Références renommées dans la page et le gabarit.
        let page = serde_json::to_string(&m.pages[0].body).unwrap();
        assert!(page.contains("collections.pieces_2\""), "{page}");
        assert!(page.contains("entry('pieces_2'"), "{page}");
        let lay = serde_json::to_string(&m.layouts[0].body).unwrap();
        assert!(lay.contains("collections.pieces_2 | neighbor"), "{lay}");
        // Commandes : gabarit, collection, réglages, puis la page.
        let cmds = commands(&dst, &m);
        let kinds: Vec<&str> = cmds
            .iter()
            .map(|c| match c {
                Command::AddLayout { .. } => "layout",
                Command::CreateCmsCollection { .. } => "create",
                Command::SetCmsCollection { .. } => "config",
                Command::SetCollectionDef { .. } => "def",
                Command::AddPage { .. } => "page",
                _ => "other",
            })
            .collect();
        assert_eq!(kinds, vec!["layout", "create", "def", "page"]);

        // Sans « ce qu'elles utilisent » : aucune collection ; choisie : elle vient.
        let m = merge(
            &dst,
            &src,
            &Selection {
                uses: false,
                ..sel.clone()
            },
            &mut |_| None,
        );
        assert!(m.collections.is_empty());
        let only = Selection {
            collections: vec!["notes".into()],
            ..Default::default()
        };
        let m = merge(&dst, &src, &only, &mut |_| None);
        assert_eq!(m.collections[0].def.id, "notes");
        assert_eq!(m.collections[0].def.folder, "content/notes");
        assert!(m.layouts.is_empty());

        // Même gabarit des deux côtés, mais la collection importée est renommée : le gabarit qui
        // la lit est apporté à part (il lirait sinon celle du site ouvert).
        let mut dst2 = dst.clone();
        dst2.layouts[1] = src.layouts[1].clone();
        let m = merge(&dst2, &src, &sel, &mut |_| None);
        assert_eq!(m.collections[0].def.id, "pieces_2");
        assert_eq!(m.layouts.len(), 1);
        assert_eq!(m.layouts[0].id, "piece-2");
        assert_eq!(m.collections[0].def.layout.as_deref(), Some("piece-2"));
        // Collection non renommée : le même gabarit est réutilisé.
        let mut dst3 = dst2.clone();
        dst3.collections.clear();
        let m = merge(
            &dst3,
            &src,
            &Selection {
                taken_folders: Default::default(),
                ..sel.clone()
            },
            &mut |_| None,
        );
        assert_eq!(m.collections[0].def.id, "pieces");
        assert!(
            m.layouts.is_empty(),
            "{:?}",
            m.layouts.iter().map(|l| &l.id).collect::<Vec<_>>()
        );
        assert_eq!(m.collections[0].def.layout.as_deref(), Some("piece"));
    }

    #[test]
    fn classes_du_selecteur() {
        assert_eq!(
            selector_classes(".a:hover .b-c > p.d_e"),
            vec!["a", "b-c", "d_e"]
        );
        assert_eq!(
            split_selector(".a, :is(.b, .c) p"),
            vec![".a", ":is(.b, .c) p"]
        );
        assert_eq!(
            rename_in_selector(".carte .carte-titre", "carte", "carte-2"),
            ".carte-2 .carte-titre"
        );
    }

    #[test]
    fn fusion_pages_composants_styles_medias() {
        let mut src = site(vec![
            rule(
                "s1",
                ":root",
                &[
                    ("--accent", "#f00"),
                    ("--pas", "var(--base)"),
                    ("--base", "8px"),
                ],
            ),
            rule(
                "s2",
                ".carte",
                &[("color", "var(--accent)"), ("padding", "var(--pas)")],
            ),
            rule("s3", ".titre", &[("font-size", "24px")]),
            rule("s4", ".carte:hover .titre", &[("color", "red")]),
            rule("s5", ".ailleurs", &[("color", "blue")]),
            rule("s6", "h1", &[("margin", "0")]),
            rule("s7", ".fond", &[("background", "url(/media/fond.jpg)")]),
        ]);
        src.components.push(Component::new(
            "carte",
            vec![el(
                "c1",
                "div",
                "carte fond",
                vec![el("c2", "h2", "titre", vec![])],
            )],
        ));
        src.pages.push(page(
            "services",
            "/services/",
            vec![
                el(
                    "p1",
                    "section",
                    "titre",
                    vec![Node::Use {
                        id: Some("u1".into()),
                        component: "carte".into(),
                        args: Default::default(),
                        variant: None,
                        attrs: vec![],
                        children: vec![],
                    }],
                ),
                Node::Element {
                    id: Some("p2".into()),
                    tag: "img".into(),
                    attrs: vec![Attr {
                        name: "src".into(),
                        value: Some("/media/photo.jpg".into()),
                        when: None,
                    }],
                    children: vec![],
                },
            ],
        ));
        // Site ouvert : `.titre` différente, page `/services/` prise, composant `carte` absent.
        let mut tgt = site(vec![
            rule("t1", ".titre", &[("font-size", "40px")]),
            rule("t2", ":root", &[("--accent", "#00f")]),
        ]);
        tgt.pages.push(page("services", "/services/", vec![]));
        let sel = Selection {
            pages: vec!["services".into()],
            components: vec![],
            uses: true,
            styles: true,
            media: true,
            ..Default::default()
        };
        let m = merge(&tgt, &src, &sel, &mut |u| {
            u.starts_with("/media/")
                .then(|| u.replace("/media/", "/media/import-"))
        });
        assert_eq!(m.pages.len(), 1);
        assert_eq!(m.pages[0].path, "/services-2/");
        assert_ne!(m.pages[0].id, "services");
        assert_eq!(m.components.len(), 1, "composant utilisé apporté");
        assert_eq!(
            m.renamed,
            vec![("titre".to_string(), "titre-2".to_string())]
        );
        let sels: Vec<String> = m
            .styles
            .iter()
            .filter_map(|i| match i {
                StyleItem::Rule(r) => Some(r.selector.clone()),
                _ => None,
            })
            .collect();
        assert!(sels.contains(&".carte".to_string()));
        assert!(sels.contains(&".titre-2".to_string()));
        assert!(sels.contains(&".carte:hover .titre-2".to_string()));
        assert!(!sels.iter().any(|s| s == ".ailleurs" || s == "h1"));
        // Variables manquantes (et celles qu'elles lisent) ; --accent déjà là.
        let vars: Vec<&str> = m.vars.iter().map(|(_, d)| d.prop.as_str()).collect();
        assert!(vars.contains(&"--pas") && vars.contains(&"--base") && !vars.contains(&"--accent"));
        // Médias : page et règle du composant.
        assert_eq!(
            m.media.get("/media/photo.jpg").map(String::as_str),
            Some("/media/import-photo.jpg")
        );
        assert!(m.media.contains_key("/media/fond.jpg"));
        let page = serde_json::to_string(&m.pages[0]).unwrap();
        assert!(page.contains("/media/import-photo.jpg") && page.contains("titre-2"));
        // Nouveaux identifiants.
        assert!(!page.contains("\"p1\""));
        let cmds = commands(&tgt, &m);
        assert!(matches!(cmds.first(), Some(Command::AddComponent { .. })));
        assert!(matches!(cmds.last(), Some(Command::AddPage { .. })));
        assert!(
            cmds.iter()
                .any(|c| matches!(c, Command::InsertDecl { rule, .. } if rule == "t2"))
        );
    }

    #[test]
    fn composant_identique_reutilise_sinon_renomme() {
        let comp = Component::new("bouton", vec![el("b1", "a", "bouton", vec![])]);
        let mut src = site(vec![rule("s1", ".bouton", &[("color", "red")])]);
        src.components.push(comp.clone());
        let mut tgt = site(vec![rule("t1", ".bouton", &[("color", "red")])]);
        let mut same = comp.clone();
        if let Node::Element { id, .. } = &mut same.body[0] {
            *id = Some("autre".into());
        }
        tgt.components.push(same);
        let sel = Selection {
            pages: vec![],
            components: vec!["bouton".into()],
            uses: true,
            styles: true,
            media: true,
            ..Default::default()
        };
        let m = merge(&tgt, &src, &sel, &mut |_| None);
        assert_eq!((m.reused, m.components.len(), m.styles.len()), (1, 0, 0));
        // Contenu différent : nouvel identifiant.
        tgt.components[0].body = vec![el("x", "button", "bouton", vec![])];
        let m = merge(&tgt, &src, &sel, &mut |_| None);
        assert_eq!(m.components.len(), 1);
        assert_eq!(m.components[0].id, "bouton-2");
        assert!(m.renamed.is_empty(), "même règle : classe gardée");
    }

    #[test]
    fn sans_ce_qu_elles_utilisent() {
        let mut src = site(vec![rule("s1", ".carte", &[("color", "red")])]);
        src.components.push(Component::new(
            "carte",
            vec![el("c1", "div", "carte", vec![])],
        ));
        src.pages.push(page(
            "a",
            "/a/",
            vec![Node::Use {
                id: Some("u".into()),
                component: "carte".into(),
                args: Default::default(),
                variant: None,
                attrs: vec![],
                children: vec![],
            }],
        ));
        let tgt = site(vec![]);
        let m = merge(
            &tgt,
            &src,
            &Selection {
                pages: vec!["a".into()],
                components: vec![],
                uses: false,
                styles: false,
                media: false,
                ..Default::default()
            },
            &mut |_| Some("/x".into()),
        );
        assert!(m.components.is_empty() && m.styles.is_empty() && m.media.is_empty());
        assert!(
            matches!(&m.pages[0].body[0], Node::Element { tag, .. } if tag == "div"),
            "contenu du composant mis à sa place"
        );
    }
}
