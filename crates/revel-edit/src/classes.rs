//! Classes du site (D-113) : relevé (règles de style, éléments qui les portent), renommage
//! partout, retrait.
//!
//! Une classe est un nom (`carte`, `about-title`) posé sur des éléments (`class="…"`) et utilisé
//! par les règles de la feuille du site (`.carte:hover .titre`). Le gestionnaire de classes de
//! l'éditeur liste chaque classe avec ses règles et ses utilisations, la renomme partout (règles,
//! éléments des pages, gabarits et composants, cibles des interactions) et retire celles qui ne
//! servent plus. Les classes d'état posées par les scripts du site (`is-active`, `rv-…`) ne sont
//! pas listées : elles ne s'écrivent pas sur les éléments.

use crate::EditError;
use crate::address::{Owner, Target};
use crate::command::Command;
use revel_model::ids::OwnerKind;
use revel_model::{Node, Site, StyleItem};
use std::collections::{BTreeMap, BTreeSet};

/// Élément qui porte une classe.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClassUse {
    pub at: Target,
    /// Balise (`div`, `a`) ou composant utilisé.
    pub tag: String,
    /// Nom du calque, s'il en a un.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Classe du site.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClassInfo {
    pub name: String,
    /// Règles de style qui la citent (identifiants).
    pub rules: Vec<String>,
    /// Éléments qui la portent.
    pub uses: Vec<ClassUse>,
}

/// Nom de classe valide : lettres, chiffres, `-`, `_`, sans commencer par un chiffre.
pub fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && !s.starts_with(|c: char| c.is_ascii_digit())
        && !s.starts_with("--")
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Classe d'état posée par un script (non listée).
pub fn is_state(s: &str) -> bool {
    s.starts_with("is-") || s.starts_with("rv-") || s.starts_with("w--")
}

fn ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_' || !c.is_ascii()
}

/// Positions des classes d'un sélecteur ou d'un bloc CSS : (début du nom, fin), après chaque `.`
/// suivi d'un nom (pas les nombres : `0.5s`).
fn class_spans(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let b: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < b.len() {
        let (pos, c) = b[i];
        // `.` précédé d'un chiffre : nombre décimal (`0.5`), pas une classe.
        let after_digit = i > 0 && b[i - 1].1.is_ascii_digit();
        if c == '.'
            && !after_digit
            && b.get(i + 1)
                .is_some_and(|(_, n)| n.is_ascii_alphabetic() || *n == '_' || *n == '-')
        {
            let start = pos + 1;
            let mut j = i + 1;
            while j < b.len() && ident(b[j].1) {
                j += 1;
            }
            let end = b.get(j).map_or(text.len(), |(p, _)| *p);
            out.push((start, end));
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// Classes citées par un sélecteur.
pub fn selector_classes(sel: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for (a, b) in class_spans(sel) {
        let c = sel[a..b].to_string();
        if !v.contains(&c) {
            v.push(c);
        }
    }
    v
}

/// Classes écrites dans un attribut `class` (les parties calculées `{{ … }}` sont ignorées).
fn attr_classes(v: &str) -> Vec<&str> {
    if v.contains("{{") || v.contains("{%") {
        return v.split_whitespace().filter(|c| valid_name(c)).collect();
    }
    v.split_whitespace().collect()
}

/// Expression écrite d'une liste de classes (`"carte grande"`), pour la classe d'une image.
pub(crate) fn quoted(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Classes d'un élément, d'une utilisation de composant ou d'une image (classe écrite).
pub(crate) fn node_classes(n: &Node) -> Option<(String, String)> {
    match n {
        Node::Element { attrs, tag, .. } => attrs
            .iter()
            .find(|a| a.name == "class")
            .and_then(|a| a.value.clone())
            .map(|v| (v, tag.clone())),
        Node::Use {
            attrs, component, ..
        } => attrs
            .iter()
            .find(|a| a.name == "class")
            .and_then(|a| a.value.clone())
            .map(|v| (v, component.clone())),
        Node::Image(img) => img
            .class
            .as_deref()
            .and_then(crate::canvas::literal)
            .map(|v| (v, "img".to_string())),
        _ => None,
    }
}

fn owner_of(kind: &OwnerKind, id: &str) -> Owner {
    match kind {
        OwnerKind::Page => Owner::Page(id.to_string()),
        OwnerKind::Layout => Owner::Layout(id.to_string()),
        OwnerKind::Component => Owner::Component(id.to_string()),
    }
}

/// Relevé des classes du site, par nom.
pub fn inventory(site: &Site) -> Vec<ClassInfo> {
    let mut map: BTreeMap<String, ClassInfo> = BTreeMap::new();
    fn entry<'m>(
        map: &'m mut BTreeMap<String, ClassInfo>,
        name: &str,
    ) -> Option<&'m mut ClassInfo> {
        if is_state(name) || !valid_name(name) {
            return None;
        }
        Some(map.entry(name.to_string()).or_insert_with(|| ClassInfo {
            name: name.to_string(),
            rules: Vec::new(),
            uses: Vec::new(),
        }))
    }
    for r in site.style_rules() {
        for c in selector_classes(&r.selector) {
            if let Some(e) = entry(&mut map, &c)
                && let Some(id) = &r.id
                && !e.rules.contains(id)
            {
                e.rules.push(id.clone());
            }
        }
    }
    for (kind, id, body) in site.owners() {
        let owner = owner_of(&kind, id);
        revel_model::ids::walk(body, &mut |n| {
            let Some(node) = revel_model::ids::node_id(n) else {
                return;
            };
            let Some((v, tag)) = node_classes(n) else {
                return;
            };
            for c in attr_classes(&v) {
                if let Some(e) = entry(&mut map, c) {
                    e.uses.push(ClassUse {
                        at: Target {
                            owner: owner.clone(),
                            node: node.to_string(),
                        },
                        tag: tag.clone(),
                        name: revel_model::layer_name(n).map(str::to_string),
                    });
                }
            }
        });
    }
    map.into_values().collect()
}

/// Raison qui place une classe proposée en tête (ajout d'une classe, D-120).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// Portée par un élément voisin de même balise (carte d'une liste de cartes).
    Sibling,
    /// Nommée d'après une classe du parent (`carte` → `carte-titre`, `carte__titre`).
    Family,
    /// Portée par un voisin d'une autre balise.
    Neighbour,
    /// Portée ailleurs par la même balise.
    SameTag,
    /// Autre classe du site.
    Other,
}

/// Classes proposées à l'ajout sur l'élément `at`, les plus probables d'abord : celles des
/// voisins de même balise, celles nommées d'après le parent, celles des autres voisins, celles de
/// la même balise ailleurs, puis les autres (plus utilisées d'abord). Les classes de l'élément et
/// les classes d'état ne sont pas proposées.
pub fn suggest(site: &Site, at: &Target) -> Vec<(String, Why)> {
    let Ok(node) = crate::address::node(site, at) else {
        return Vec::new();
    };
    let (own, tag) = node_classes(node)
        .map(|(v, t)| {
            (
                attr_classes(&v)
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
                t,
            )
        })
        .unwrap_or_else(|| {
            let tag = match node {
                Node::Element { tag, .. } => tag.clone(),
                Node::Image(_) => "img".into(),
                Node::Use { component, .. } => component.clone(),
                _ => String::new(),
            };
            (Vec::new(), tag)
        });
    let inv = inventory(site);
    let mut best: BTreeMap<String, Why> = BTreeMap::new();
    let mut put = |name: &str, why: Why| {
        if own.iter().any(|o| o == name) || is_state(name) || !valid_name(name) {
            return;
        }
        let e = best.entry(name.to_string()).or_insert(why);
        if why < *e {
            *e = why;
        }
    };
    if let Ok((parent, _)) = crate::address::locate(site, at) {
        if let Ok(list) = crate::address::list(site, &parent) {
            for n in list {
                if revel_model::ids::node_id(n) == Some(at.node.as_str()) {
                    continue;
                }
                if let Some((v, t)) = node_classes(n) {
                    let why = if t == tag {
                        Why::Sibling
                    } else {
                        Why::Neighbour
                    };
                    for c in attr_classes(&v) {
                        put(c, why);
                    }
                }
            }
        }
        let parent_classes: Vec<String> = parent
            .node
            .as_ref()
            .and_then(|id| {
                crate::address::node(
                    site,
                    &Target {
                        owner: at.owner.clone(),
                        node: id.clone(),
                    },
                )
                .ok()
            })
            .and_then(node_classes)
            .map(|(v, _)| attr_classes(&v).into_iter().map(str::to_string).collect())
            .unwrap_or_default();
        // Famille : nommées d'après une classe du parent (`carte-titre` dans `carte`), ou de même
        // racine que le parent ou l'élément (`text-small` pour un `text-body`).
        let stem = |c: &str| {
            c.split(['-', '_'])
                .next()
                .filter(|s| s.len() >= 3 && s.len() < c.len())
                .map(str::to_string)
        };
        let mut roots: Vec<String> = parent_classes.clone();
        roots.extend(parent_classes.iter().filter_map(|c| stem(c)));
        roots.extend(own.iter().filter_map(|c| stem(c)));
        for c in &inv {
            if roots.iter().any(|p| {
                c.name.len() > p.len()
                    && c.name.starts_with(p.as_str())
                    && matches!(c.name.as_bytes()[p.len()], b'-' | b'_')
            }) {
                put(&c.name, Why::Family);
            }
        }
    }
    for c in &inv {
        if c.uses.iter().any(|u| u.tag == tag) {
            put(&c.name, Why::SameTag);
        } else {
            put(&c.name, Why::Other);
        }
    }
    let uses = |n: &str| inv.iter().find(|c| c.name == n).map_or(0, |c| c.uses.len());
    let mut out: Vec<(String, Why)> = best.into_iter().collect();
    out.sort_by(|(a, wa), (b, wb)| wa.cmp(wb).then(uses(b).cmp(&uses(a))).then(a.cmp(b)));
    out
}

/// `text` avec la classe `from` remplacée par `to`, mot entier (`.carte` mais pas `.carte-titre`) :
/// `dot`, dans du CSS ou une cible (`.carte`) ; sinon dans une liste de classes (`carte grande`).
pub(crate) fn replace_token(text: &str, from: &str, to: &str, dot: bool) -> String {
    if dot {
        let mut out = String::new();
        let mut last = 0;
        for (a, b) in class_spans(text) {
            if &text[a..b] == from {
                out.push_str(&text[last..a]);
                out.push_str(to);
                last = b;
            }
        }
        out.push_str(&text[last..]);
        out
    } else {
        let mut out = String::new();
        let mut word = String::new();
        let flush = |w: &mut String, out: &mut String| {
            out.push_str(if w == from { to } else { w.as_str() });
            w.clear();
        };
        for c in text.chars() {
            if c.is_whitespace() {
                flush(&mut word, &mut out);
                out.push(c);
            } else {
                word.push(c);
            }
        }
        flush(&mut word, &mut out);
        out
    }
}

/// Classes d'un arbre renommées (`from` → `to`) : listes de classes, cibles des interactions,
/// images.
pub(crate) fn rename_in(nodes: &mut [Node], map: &[(String, String)]) {
    for n in nodes {
        match n {
            Node::Element { attrs, .. } | Node::Use { attrs, .. } => {
                for a in attrs.iter_mut() {
                    let Some(v) = &a.value else { continue };
                    let dot = match a.name.as_str() {
                        "class" => false,
                        "data-revel-on" => true,
                        _ => continue,
                    };
                    let mut v = v.clone();
                    for (f, t) in map {
                        v = replace_token(&v, f, t, dot);
                    }
                    a.value = Some(v);
                }
            }
            Node::Image(img) => {
                if let Some(v) = img.class.as_deref().and_then(crate::canvas::literal) {
                    let mut v = v;
                    for (f, t) in map {
                        v = replace_token(&v, f, t, false);
                    }
                    img.class = Some(quoted(&v));
                }
                // Classes calculées et cibles des interactions de son `<img>` (D-223).
                for a in img.attrs.iter_mut() {
                    let dot = match a.name.as_str() {
                        "class" => false,
                        "data-revel-on" => true,
                        _ => continue,
                    };
                    if let Some(v) = &a.value {
                        let mut v = v.clone();
                        for (f, t) in map {
                            v = replace_token(&v, f, t, dot);
                        }
                        a.value = Some(v);
                    }
                }
            }
            _ => {}
        }
        for list in revel_model::ids::child_lists_mut(n) {
            rename_in(list, map);
        }
    }
}

/// Renomme une classe partout ; renvoie le nombre de règles et d'éléments changés.
pub(crate) fn rename(site: &mut Site, from: &str, to: &str) -> Result<(usize, usize), EditError> {
    if !valid_name(to) || is_state(to) {
        return Err(EditError::InvalidClass(to.to_string()));
    }
    if from == to {
        return Err(EditError::InvalidClass(to.to_string()));
    }
    if inventory(site).iter().any(|c| c.name == to) {
        return Err(EditError::ClassTaken(to.to_string()));
    }
    let mut rules = 0;
    if let Some(sheet) = site.stylesheet.as_mut() {
        for item in &mut sheet.items {
            match item {
                StyleItem::Rule(r) => {
                    let n = replace_token(&r.selector, from, to, true);
                    if n != r.selector {
                        r.selector = n;
                        rules += 1;
                    }
                }
                StyleItem::Raw { css } => {
                    let n = replace_token(css, from, to, true);
                    if n != *css {
                        *css = n;
                        rules += 1;
                    }
                }
                StyleItem::Comment { .. } => {}
            }
        }
    }
    let mut nodes = 0;
    fn walk(
        nodes: &mut [Node],
        f: &mut dyn FnMut(&mut Vec<revel_model::Attr>),
        g: &mut dyn FnMut(&mut revel_model::ImageNode),
    ) {
        for n in nodes {
            match n {
                Node::Element { attrs, .. } | Node::Use { attrs, .. } => f(attrs),
                // Image : classe du raccourci (`g`), cibles de ses interactions (`f`, D-223).
                Node::Image(img) => {
                    g(img);
                    f(&mut img.attrs);
                }
                _ => {}
            }
            for list in revel_model::ids::child_lists_mut(n) {
                walk(list, f, g);
            }
        }
    }
    let mut fix = |attrs: &mut Vec<revel_model::Attr>| {
        for a in attrs.iter_mut() {
            let Some(v) = &a.value else { continue };
            let n = match a.name.as_str() {
                "class" => replace_token(v, from, to, false),
                // Cibles des interactions (`.carte`, `closest:.carte`).
                "data-revel-on" => replace_token(v, from, to, true),
                _ => continue,
            };
            if n != *v {
                a.value = Some(n);
                if a.name == "class" {
                    nodes += 1;
                }
            }
        }
    };
    // Image : classe écrite entre guillemets (`"carte__image"`).
    let mut images = 0;
    let mut fix_image = |img: &mut revel_model::ImageNode| {
        let Some(v) = img.class.as_deref().and_then(crate::canvas::literal) else {
            return;
        };
        let n = replace_token(&v, from, to, false);
        if n != v {
            img.class = Some(quoted(&n));
            images += 1;
        }
    };
    for p in &mut site.pages {
        walk(&mut p.body, &mut fix, &mut fix_image);
    }
    for l in &mut site.layouts {
        walk(&mut l.body, &mut fix, &mut fix_image);
    }
    for c in &mut site.components {
        walk(&mut c.body, &mut fix, &mut fix_image);
    }
    Ok((rules, nodes + images))
}

/// Commandes qui retirent une classe : des éléments qui la portent, et ses règles (une règle à
/// plusieurs sélecteurs garde les autres).
pub fn remove_commands(site: &Site, name: &str) -> Result<Vec<Command>, EditError> {
    let info = inventory(site)
        .into_iter()
        .find(|c| c.name == name)
        .ok_or_else(|| EditError::NotFound(format!("classe « {name} »")))?;
    let mut out = Vec::new();
    for u in &info.uses {
        let node = crate::address::node(site, &u.at)?;
        if let Node::Image(img) = node {
            let v = img
                .class
                .as_deref()
                .and_then(crate::canvas::literal)
                .unwrap_or_default();
            let rest: Vec<&str> = v.split_whitespace().filter(|c| *c != name).collect();
            let mut image = img.clone();
            image.class = (!rest.is_empty()).then(|| quoted(&rest.join(" ")));
            out.push(Command::SetImage {
                at: u.at.clone(),
                image,
            });
            continue;
        }
        let (Node::Element { attrs, .. } | Node::Use { attrs, .. }) = node else {
            continue;
        };
        let v = attrs
            .iter()
            .find(|a| a.name == "class")
            .and_then(|a| a.value.clone())
            .unwrap_or_default();
        let rest: Vec<&str> = v.split_whitespace().filter(|c| *c != name).collect();
        out.push(if rest.is_empty() {
            Command::RemoveAttr {
                at: u.at.clone(),
                name: "class".into(),
            }
        } else {
            Command::SetAttr {
                at: u.at.clone(),
                name: "class".into(),
                value: Some(rest.join(" ")),
            }
        });
    }
    for r in site.style_rules() {
        let Some(id) = &r.id else { continue };
        if !info.rules.contains(id) {
            continue;
        }
        let keep: Vec<&str> = r
            .selector
            .split(',')
            .map(str::trim)
            .filter(|s| !selector_classes(s).iter().any(|c| c == name))
            .collect();
        out.push(if keep.is_empty() {
            Command::RemoveRule { rule: id.clone() }
        } else {
            Command::SetSelector {
                rule: id.clone(),
                selector: keep.join(", "),
            }
        });
    }
    Ok(out)
}

/// Classe « simple » : toutes ses règles la visent seule (`.carte`, `.carte:hover`), sans autre
/// classe ni élément autour. Renvoie sa signature : état, requête média et valeurs de chaque
/// règle, triés (deux classes de même signature donnent le même rendu).
fn signature(site: &Site, info: &ClassInfo) -> Option<Vec<(String, String, String)>> {
    let mut sig = Vec::new();
    for r in site.style_rules() {
        let Some(id) = &r.id else { continue };
        if !info.rules.contains(id) {
            continue;
        }
        let rest = r.selector.strip_prefix(&format!(".{}", info.name))?;
        if rest.contains([' ', '>', '+', '~', ',', '.']) {
            return None;
        }
        let decls = r
            .decls
            .iter()
            .map(|d| {
                format!(
                    "{}:{}{}",
                    d.prop,
                    d.value,
                    if d.important { "!" } else { "" }
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        sig.push((rest.to_string(), r.media.clone().unwrap_or_default(), decls));
    }
    sig.sort();
    (!sig.is_empty()).then_some(sig)
}

/// Commandes qui remplacent la classe `from` par `into` sur les éléments et retirent ses règles
/// (les deux classes ont les mêmes valeurs).
fn merge_commands(site: &Site, from: &ClassInfo, into: &str) -> Result<Vec<Command>, EditError> {
    let mut out = Vec::new();
    let swap = |v: &str| {
        let mut seen: Vec<&str> = Vec::new();
        let replaced = replace_token(v, &from.name, into, false);
        // Liste écrite : pas deux fois la même classe.
        if !replaced.contains('{') {
            for w in replaced.split_whitespace() {
                if !seen.contains(&w) {
                    seen.push(w);
                }
            }
            return seen.join(" ");
        }
        replaced
    };
    for u in &from.uses {
        match crate::address::node(site, &u.at)? {
            Node::Image(img) => {
                let v = img
                    .class
                    .as_deref()
                    .and_then(crate::canvas::literal)
                    .unwrap_or_default();
                let mut image = img.clone();
                image.class = Some(quoted(&swap(&v)));
                out.push(Command::SetImage {
                    at: u.at.clone(),
                    image,
                });
            }
            Node::Element { attrs, .. } | Node::Use { attrs, .. } => {
                let v = attrs
                    .iter()
                    .find(|a| a.name == "class")
                    .and_then(|a| a.value.clone())
                    .unwrap_or_default();
                out.push(Command::SetAttr {
                    at: u.at.clone(),
                    name: "class".into(),
                    value: Some(swap(&v)),
                });
            }
            _ => {}
        }
    }
    for id in &from.rules {
        out.push(Command::RemoveRule { rule: id.clone() });
    }
    Ok(out)
}

/// Classes regroupées (D-178) : les classes de mêmes valeurs deviennent une seule classe, nommée
/// d'après leur nom commun sans numéro (`titre-2`, `titre-5` → `titre`) quand ce nom est libre.
/// Renvoie la commande (annulable d'un coup) et le nombre de classes retirées ; `None` : rien à
/// regrouper.
pub fn organize(site: &Site) -> Option<(Command, usize)> {
    let all = inventory(site);
    let mut groups: BTreeMap<Vec<(String, String, String)>, Vec<&ClassInfo>> = BTreeMap::new();
    for c in &all {
        // Styles de texte (D-207) : gardés tels quels, même de valeurs égales.
        if c.uses.is_empty() || site.settings.text_styles.iter().any(|t| t.class == c.name) {
            continue;
        }
        if let Some(sig) = signature(site, c) {
            groups.entry(sig).or_default().push(c);
        }
    }
    let base_of = |name: &str| {
        let t = name.trim_end_matches(|c: char| c.is_ascii_digit());
        if t.len() < name.len() && t.ends_with('-') {
            t.trim_end_matches('-').to_string()
        } else {
            name.to_string()
        }
    };
    let mut taken: Vec<String> = all.iter().map(|c| c.name.clone()).collect();
    let mut commands = Vec::new();
    let mut removed = 0;
    let order = RuleOrder::new(site, &all);
    for group in groups.values().filter(|g| g.len() > 1) {
        let keep = group[0];
        let mut merged = false;
        for other in &group[1..] {
            // Rang des règles : regrouper ne doit pas changer laquelle l'emporte sur les autres
            // classes des mêmes éléments.
            if !order.same_cascade(site, other, keep) {
                continue;
            }
            commands.extend(merge_commands(site, other, &keep.name).ok()?);
            taken.retain(|n| n != &other.name);
            removed += 1;
            merged = true;
        }
        // Nom sans numéro, s'il n'est pas celui d'une autre classe.
        let base = base_of(&keep.name);
        if merged
            && base != keep.name
            && valid_name(&base)
            && !is_state(&base)
            && !taken.contains(&base)
        {
            commands.push(Command::RenameClass {
                from: keep.name.clone(),
                to: base.clone(),
            });
            taken.retain(|n| n != &keep.name);
            taken.push(base);
        }
    }
    (removed > 0).then_some((Command::Batch { commands }, removed))
}

/// Rang et propriétés des règles de chaque classe, pour savoir si deux classes de mêmes valeurs
/// l'emportent de la même façon sur les autres classes d'un élément.
struct RuleOrder {
    /// Par classe : premier et dernier rang de ses règles, familles de propriétés réglées.
    by_class: BTreeMap<String, (usize, usize, BTreeSet<String>)>,
}

impl RuleOrder {
    fn new(site: &Site, all: &[ClassInfo]) -> Self {
        let rank: BTreeMap<&str, (usize, &revel_model::StyleRule)> = site
            .style_rules()
            .enumerate()
            .filter_map(|(i, r)| Some((r.id.as_deref()?, (i, r))))
            .collect();
        let mut by_class = BTreeMap::new();
        for c in all {
            let mut span: Option<(usize, usize)> = None;
            let mut props = BTreeSet::new();
            for id in &c.rules {
                let Some((i, r)) = rank.get(id.as_str()) else {
                    continue;
                };
                span = Some(span.map_or((*i, *i), |(a, b)| (a.min(*i), b.max(*i))));
                // Famille : `margin-top` et `margin` se disputent la même valeur.
                props.extend(
                    r.decls
                        .iter()
                        .map(|d| d.prop.split('-').next().unwrap_or(&d.prop).to_string()),
                );
            }
            if let Some((a, b)) = span {
                by_class.insert(c.name.clone(), (a, b, props));
            }
        }
        Self { by_class }
    }

    /// Les éléments qui portent `from` gardent le même rendu avec les règles de `into` à la
    /// place : chaque autre classe qu'ils portent et qui règle une même propriété est du même
    /// côté (avant ou après) des deux.
    fn same_cascade(&self, site: &Site, from: &ClassInfo, into: &ClassInfo) -> bool {
        let (Some(f), Some(t)) = (self.by_class.get(&from.name), self.by_class.get(&into.name))
        else {
            return false;
        };
        from.uses.iter().all(|u| {
            let Ok(Node::Element { attrs, .. }) = crate::address::node(site, &u.at) else {
                // Utilisation de composant, classe écrite ailleurs : pas de regroupement.
                return false;
            };
            let Some(list) = attrs
                .iter()
                .find(|a| a.name == "class")
                .and_then(|a| a.value.as_deref())
            else {
                return false;
            };
            list.split_whitespace()
                .filter(|c| *c != from.name && *c != into.name)
                .all(|c| {
                    let Some(o) = self.by_class.get(c) else {
                        return true;
                    };
                    if o.2.is_disjoint(&f.2) {
                        return true;
                    }
                    let before = |x: &(usize, usize, BTreeSet<String>)| x.1 < o.0;
                    let after = |x: &(usize, usize, BTreeSet<String>)| x.0 > o.1;
                    (before(f) && before(t)) || (after(f) && after(t))
                })
        })
    }
}

/// Classe propre de la racine d'un composant (audit P4, D-207) : quand sa classe principale est
/// aussi portée hors du composant, ses variantes (`.carte:hover`, `.carte.is-sombre`) viseraient
/// aussi ces éléments. Une classe à lui est placée en tête de sa racine et les règles de ses
/// variantes passent sur elle. `None` : classe déjà à lui (ou composant sans racine à classe).
pub fn component_own_root(site: &Site, comp: &str) -> Option<(String, Vec<Command>)> {
    let c = site.component(comp)?;
    let root = c.root_class()?;
    let Node::Element {
        id: Some(root_id),
        attrs,
        ..
    } = c.root()?
    else {
        return None;
    };
    let info = inventory(site).into_iter().find(|x| x.name == root)?;
    let outside = info
        .uses
        .iter()
        .any(|u| u.at.owner != Owner::Component(comp.to_string()));
    if !outside {
        return None;
    }
    let taken: Vec<String> = inventory(site).into_iter().map(|x| x.name).collect();
    let mut name = format!("{root}-{}", revel_model::slugify(comp));
    let mut n = 2;
    while taken.contains(&name) || !valid_name(&name) {
        name = format!("{root}-c{n}");
        n += 1;
    }
    let value = attrs
        .iter()
        .find(|a| a.name == "class" && a.when.is_none())
        .and_then(|a| a.value.clone())
        .unwrap_or_default();
    let mut cmds = vec![Command::SetAttr {
        at: Target {
            owner: Owner::Component(comp.to_string()),
            node: root_id.clone(),
        },
        name: "class".into(),
        value: Some(format!("{name} {value}")),
    }];
    // Règles des variantes : `.racine<suffixe>` devient `.nouvelle<suffixe>`.
    for v in &c.variants {
        let from = format!(".{root}{}", v.suffix());
        let to = format!(".{name}{}", v.suffix());
        for r in site.style_rules() {
            let Some(id) = &r.id else { continue };
            let hit = r.selector.split(',').any(|p| {
                let p = p.trim();
                p == from
                    || p.starts_with(&format!("{from} "))
                    || p.starts_with(&format!("{from}."))
                    || p.starts_with(&format!("{from}:"))
            });
            if hit {
                let sel = r
                    .selector
                    .split(',')
                    .map(|p| {
                        let t = p.trim();
                        match t.strip_prefix(&from) {
                            Some(rest) if rest.is_empty() || rest.starts_with([' ', '.', ':']) => {
                                format!("{to}{rest}")
                            }
                            _ => t.to_string(),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                cmds.push(Command::SetSelector {
                    rule: id.clone(),
                    selector: sel,
                });
            }
        }
    }
    Some((name, cmds))
}

#[cfg(test)]
mod tests {
    use super::*;
    use revel_model::{Attr, StyleRule, Stylesheet};

    fn el(id: &str, class: &str, on: Option<&str>) -> Node {
        let mut attrs = vec![Attr {
            name: "class".into(),
            value: Some(class.into()),
            when: None,
        }];
        if let Some(on) = on {
            attrs.push(Attr {
                name: "data-revel-on".into(),
                value: Some(on.into()),
                when: None,
            });
        }
        Node::Element {
            id: Some(id.into()),
            tag: "div".into(),
            attrs,
            children: vec![],
        }
    }

    fn site() -> Site {
        let mut s = Site::new("t", "fr");
        let mut p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        p.body = vec![
            el("a1", "carte carte-grande", None),
            el(
                "a2",
                "carte-titre is-active",
                Some("click class:is-open closest:.carte"),
            ),
            Node::Image(revel_model::ImageNode {
                id: Some("i1".into()),
                src: "\"/media/a.jpg\"".into(),
                class: Some("\"carte-image\"".into()),
                ..Default::default()
            }),
        ];
        s.pages.push(p);
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                StyleItem::Rule(StyleRule {
                    id: Some("r1".into()),
                    selector: ".carte:hover .carte-titre".into(),
                    ..Default::default()
                }),
                StyleItem::Rule(StyleRule {
                    id: Some("r2".into()),
                    selector: ".carte, .vieille".into(),
                    ..Default::default()
                }),
                StyleItem::Rule(StyleRule {
                    id: Some("r3".into()),
                    selector: ".vieille.is-active".into(),
                    ..Default::default()
                }),
            ],
        });
        s
    }

    /// Classes de mêmes valeurs regroupées sous un nom sans numéro ; une classe entourée d'autres
    /// Regrouper ne change pas le rendu : une classe dont les règles sont de l'autre côté d'une
    /// classe du même élément (qui règle la même propriété) reste à part.
    #[test]
    fn regroupement_garde_la_cascade() {
        use revel_model::Decl;
        let mut s = Site::new("t", "fr");
        let mut p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        // `boite-2` vient après `pile` : l'élément est en `flex` ; avec `boite-1` (avant
        // `pile`), il passerait en `block`.
        p.body = vec![el("a1", "boite-2 pile", None), el("a2", "boite-1", None)];
        s.pages.push(p);
        let rule = |id: &str, sel: &str, prop: &str, value: &str| {
            StyleItem::Rule(StyleRule {
                id: Some(id.into()),
                selector: sel.into(),
                media: None,
                decls: vec![Decl {
                    prop: prop.into(),
                    value: value.into(),
                    important: false,
                }],
            })
        };
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule("r1", ".boite-1", "display", "flex"),
                rule("r2", ".pile", "display", "block"),
                rule("r3", ".boite-2", "display", "flex"),
            ],
        });
        assert!(organize(&s).is_none());
        // Autre propriété sur la classe voisine : plus de conflit, regroupées.
        if let Some(StyleItem::Rule(r)) = s.stylesheet.as_mut().map(|x| &mut x.items[1]) {
            r.decls[0].prop = "color".into();
        }
        assert_eq!(organize(&s).map(|(_, n)| n), Some(1));
    }

    /// sélecteurs ou de valeurs différentes reste à part ; annulable d'un coup (D-178).
    #[test]
    fn classes_regroupees() {
        use revel_model::Decl;
        let mut s = Site::new("t", "fr");
        let mut p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        p.body = vec![
            el("a1", "titre-2", None),
            el("a2", "titre-5 marge", None),
            el("a3", "titre-7", None),
            el("a4", "texte-1", None),
        ];
        s.pages.push(p);
        let rule = |id: &str, sel: &str, media: Option<&str>, value: &str| {
            StyleItem::Rule(StyleRule {
                id: Some(id.into()),
                selector: sel.into(),
                media: media.map(str::to_string),
                decls: vec![Decl {
                    prop: "font-size".into(),
                    value: value.into(),
                    important: false,
                }],
            })
        };
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule("r1", ".titre-2", None, "40px"),
                rule("r2", ".titre-2:hover", None, "41px"),
                rule("r3", ".titre-5", None, "40px"),
                rule("r4", ".titre-5:hover", None, "41px"),
                // Mêmes valeurs de base, mais pas le même survol : à part.
                rule("r5", ".titre-7", None, "40px"),
                rule("r6", ".texte-1", None, "16px"),
                rule("r7", ".marge", Some("(max-width: 600px)"), "12px"),
            ],
        });
        let before = serde_json::to_string(&s).unwrap();
        let (cmd, removed) = organize(&s).expect("classes à regrouper");
        assert_eq!(removed, 1);
        let undo = crate::apply(&mut s, &cmd).unwrap();
        let classes = |s: &Site, id: &str| match crate::address::node(
            s,
            &Target {
                owner: Owner::Page("index".into()),
                node: id.into(),
            },
        )
        .unwrap()
        {
            Node::Element { attrs, .. } => attrs[0].value.clone().unwrap(),
            _ => String::new(),
        };
        assert_eq!(classes(&s, "a1"), "titre");
        assert_eq!(classes(&s, "a2"), "titre marge");
        assert_eq!(classes(&s, "a3"), "titre-7");
        let sels: Vec<&str> = s.style_rules().map(|r| r.selector.as_str()).collect();
        assert_eq!(
            sels,
            vec![".titre", ".titre:hover", ".titre-7", ".texte-1", ".marge"]
        );
        assert!(organize(&s).is_none());
        crate::apply(&mut s, &undo).unwrap();
        assert_eq!(serde_json::to_string(&s).unwrap(), before);
    }

    #[test]
    fn releve() {
        let inv = inventory(&site());
        let names: Vec<&str> = inv.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "carte",
                "carte-grande",
                "carte-image",
                "carte-titre",
                "vieille"
            ]
        );
        assert_eq!(inv[2].uses.len(), 1);
        assert_eq!(inv[2].uses[0].tag, "img");
        let carte = &inv[0];
        assert_eq!(carte.rules, vec!["r1", "r2"]);
        assert_eq!(carte.uses.len(), 1);
        assert!(inv[4].uses.is_empty() && inv[4].rules == vec!["r2", "r3"]);
    }

    #[test]
    fn classes_proposees_selon_le_contexte() {
        let mut s = site();
        // Liste de cartes : une carte vide à côté des autres, un titre vide dans une carte.
        let mut list = el("l", "liste", None);
        let mut carte = el("c1", "carte", None);
        if let Node::Element { children, .. } = &mut carte {
            children.push(el("t1", "carte-titre", None));
            children.push(Node::Element {
                id: Some("t2".into()),
                tag: "p".into(),
                attrs: vec![],
                children: vec![],
            });
        }
        let vide = Node::Element {
            id: Some("c2".into()),
            tag: "div".into(),
            attrs: vec![],
            children: vec![],
        };
        if let Node::Element { children, .. } = &mut list {
            children.push(carte);
            children.push(vide);
        }
        s.pages[0].body.push(list);
        let at = |n: &str| Target {
            owner: Owner::Page("index".into()),
            node: n.into(),
        };
        let got = suggest(&s, &at("c2"));
        assert_eq!(got[0], ("carte".to_string(), Why::Sibling));
        // Nommées d'après la classe du parent : `carte-…` en tête pour le paragraphe vide.
        let got = suggest(&s, &at("t2"));
        assert_eq!(got[0], ("carte-titre".to_string(), Why::Family));
        assert!(
            got.iter()
                .any(|(n, w)| n == "carte-grande" && *w == Why::Family)
        );
        // Ni les classes de l'élément, ni les classes d'état.
        let got = suggest(&s, &at("a2"));
        assert!(
            !got.iter()
                .any(|(n, _)| n == "carte-titre" || n.starts_with("is-"))
        );
        assert!(got.iter().any(|(n, _)| n == "vieille"));
    }

    #[test]
    fn renommer_partout_et_revenir() {
        let mut s = site();
        let before = s.clone();
        let inv = crate::command::apply(
            &mut s,
            &Command::RenameClass {
                from: "carte".into(),
                to: "projet".into(),
            },
        )
        .unwrap();
        let json = serde_json::to_string(&s).unwrap();
        assert!(
            json.contains("\"projet carte-grande\"") && json.contains("closest:.projet"),
            "{json}"
        );
        assert!(
            json.contains(".projet:hover .carte-titre") && json.contains(".projet, .vieille"),
            "{json}"
        );
        assert!(!json.contains(".carte:") && json.contains("carte-titre"));
        crate::command::apply(&mut s, &inv).unwrap();
        assert_eq!(s, before);
        // Classe d'une image renommée et retirée.
        let inv = crate::command::apply(
            &mut s,
            &Command::RenameClass {
                from: "carte-image".into(),
                to: "visuel".into(),
            },
        )
        .unwrap();
        assert!(
            serde_json::to_string(&s.pages)
                .unwrap()
                .contains(r#""class":"\"visuel\"""#)
        );
        crate::command::apply(&mut s, &inv).unwrap();
        assert_eq!(s, before);
        // Nom déjà pris ou invalide : refusé.
        for to in ["carte-titre", "2col", "is-x", "a b"] {
            assert!(
                crate::command::apply(
                    &mut s,
                    &Command::RenameClass {
                        from: "carte".into(),
                        to: to.into()
                    }
                )
                .is_err(),
                "{to}"
            );
        }
    }

    #[test]
    fn retirer() {
        let mut s = site();
        let cmds = remove_commands(&s, "vieille").unwrap();
        assert_eq!(cmds.len(), 2);
        crate::command::apply(&mut s, &Command::Batch { commands: cmds }).unwrap();
        let json = serde_json::to_string(&s.stylesheet).unwrap();
        assert!(
            json.contains("\"selector\":\".carte\"") && !json.contains("vieille"),
            "{json}"
        );
        let cmds = remove_commands(&s, "carte-grande").unwrap();
        crate::command::apply(&mut s, &Command::Batch { commands: cmds }).unwrap();
        assert!(
            serde_json::to_string(&s.pages)
                .unwrap()
                .contains("\"value\":\"carte\"")
        );
        let cmds = remove_commands(&s, "carte-image").unwrap();
        crate::command::apply(&mut s, &Command::Batch { commands: cmds }).unwrap();
        assert!(
            !serde_json::to_string(&s.pages)
                .unwrap()
                .contains("carte-image")
        );
    }

    /// Audit P4 : la variante de survol d'un composant ne vise plus les éléments hors du composant
    /// qui portent la même classe.
    #[test]
    fn racine_de_composant_a_elle() {
        let mut s = site();
        let mut c = revel_model::Component::new("avantage", vec![el("root", "carte", None)]);
        c.variants.push(revel_model::Variant {
            id: "survol".into(),
            name: None,
            kind: revel_model::VariantKind::Hover,
        });
        s.components.push(c);
        if let Some(sh) = s.stylesheet.as_mut() {
            sh.items.push(StyleItem::Rule(StyleRule {
                id: Some("v1".into()),
                selector: ".carte:hover, .carte:hover .titre".into(),
                ..Default::default()
            }));
        }
        let (name, cmds) =
            component_own_root(&s, "avantage").expect("classe partagée hors du composant");
        crate::apply(&mut s, &Command::Batch { commands: cmds }).unwrap();
        assert_eq!(
            s.component("avantage").unwrap().root_class().as_deref(),
            Some(name.as_str())
        );
        let v = s
            .style_rules()
            .find(|r| r.id.as_deref() == Some("v1"))
            .unwrap();
        assert_eq!(v.selector, format!(".{name}:hover, .{name}:hover .titre"));
        // `.carte` seule (règles de base) reste partagée ; plus rien à faire ensuite.
        assert!(s.style_rules().any(|r| r.selector == ".carte, .vieille"));
        assert!(component_own_root(&s, "avantage").is_none());
    }
}
