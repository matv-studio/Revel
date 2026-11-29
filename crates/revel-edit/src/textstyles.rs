//! Styles de texte nommés (D-207) : « Titre 1 », « Texte »… réglés une fois, suivis par les calques
//! qui portent leur classe (`ts-…`). Un style est une règle de la classe à l'état normal, plus une
//! par point de rupture ; ses règles sont mises à la fin de la feuille quand il est créé, pour
//! l'emporter sur les classes partagées écrites avant lui (blocs, modèles), tandis que les réglages
//! propres d'un calque, écrits ensuite ou plus précis, l'emportent sur le style.

use crate::Command;
use crate::address::Target;
use revel_model::{Decl, Node, Site, StyleItem, StyleRule, TextStyle};

/// Propriétés d'un style de texte. La couleur en fait partie (réglable dans Settings › Styles) ;
/// un style créé d'après un calque ne la prend que si le calque la règle lui-même.
pub const PROPS: &[&str] = &[
    "font-family",
    "font-weight",
    "font-style",
    "font-size",
    "line-height",
    "letter-spacing",
    "text-transform",
    "color",
];

/// Valeurs par largeur : (requête média, `None` pour l'ordinateur ; propriétés).
pub type ByMedia = Vec<(Option<String>, Vec<(String, String)>)>;

/// La classe est celle d'un style de texte.
pub fn is_style(site: &Site, class: &str) -> bool {
    site.settings.text_styles.iter().any(|t| t.class == class)
}

/// Classes sans celles des styles de texte (classes réglées par le panneau Styles).
pub fn without_styles(site: &Site, classes: &[String]) -> Vec<String> {
    classes
        .iter()
        .filter(|c| !is_style(site, c))
        .cloned()
        .collect()
}

/// Style suivi par un élément d'après ses classes.
pub fn style_of<'a>(site: &'a Site, classes: &[String]) -> Option<&'a TextStyle> {
    site.settings
        .text_styles
        .iter()
        .find(|t| classes.contains(&t.class))
}

/// Classe libre pour un nouveau style nommé `name`.
pub fn free_class(site: &Site, name: &str) -> String {
    let base = match revel_model::slugify(name) {
        s if s.is_empty() => "ts-style".to_string(),
        s => format!("ts-{s}"),
    };
    let taken = |c: &str| {
        site.settings.text_styles.iter().any(|t| t.class == c)
            || site.style_rules().any(|r| {
                crate::merge::selector_classes(&r.selector)
                    .iter()
                    .any(|x| x == c)
            })
            || crate::classes::inventory(site)
                .iter()
                .any(|i| i.name == c && !i.uses.is_empty())
    };
    let mut c = base.clone();
    let mut n = 2;
    while taken(&c) {
        c = format!("{base}-{n}");
        n += 1;
    }
    c
}

/// Règles d'un style (état normal), dans l'ordre de la feuille.
pub fn rules_of<'a>(site: &'a Site, class: &str) -> Vec<&'a StyleRule> {
    let sel = format!(".{class}");
    site.style_rules()
        .filter(|r| r.selector.trim() == sel)
        .collect()
}

/// Valeur d'une propriété du style écrite à la largeur `media` (sans : ordinateur).
pub fn value(site: &Site, class: &str, media: Option<&str>, prop: &str) -> Option<String> {
    rules_of(site, class)
        .into_iter()
        .filter(|r| r.media.as_deref() == media)
        .flat_map(|r| r.decls.iter())
        .rev()
        .find(|d| d.prop == prop)
        .map(|d| d.value.clone())
}

/// Valeur en vigueur à la largeur `media` : écrite à cette largeur, sinon à une plus large
/// (ordinateur en dernier), avec la largeur d'où elle vient.
pub fn effective(
    site: &Site,
    class: &str,
    media: Option<&str>,
    prop: &str,
) -> Option<(String, Option<String>)> {
    let order = media_order(site);
    let rank = rank_of(&order, media);
    let mut chain: Vec<&Option<String>> = order.iter().take(rank + 1).collect();
    // Plus proche d'abord : la largeur demandée, puis les plus larges.
    chain.reverse();
    // « À partir de » : ses voisins plus étroits ne la concernent pas ; seule la base suit.
    if media.is_some_and(|m| m.contains("min-width")) {
        chain.retain(|m| m.is_none() || m.as_deref() == media);
    } else {
        chain.retain(|m| m.as_deref().is_none_or(|x| !x.contains("min-width")));
    }
    chain
        .into_iter()
        .find_map(|m| value(site, class, m.as_deref(), prop).map(|v| (v, m.clone())))
}

/// Comme [`effective`], avec la place dans la feuille de la règle qui donne la valeur (ordre de
/// la cascade : à précision égale, la dernière l'emporte).
pub fn effective_at(
    site: &Site,
    class: &str,
    media: Option<&str>,
    prop: &str,
) -> Option<(String, usize)> {
    let (v, m) = effective(site, class, media, prop)?;
    let idx = rules_of(site, class)
        .into_iter()
        .filter(|r| r.media == m && r.decls.iter().any(|d| d.prop == prop))
        .filter_map(|r| index_of(site, r))
        .max()?;
    Some((v, idx))
}

/// Précision d'un sélecteur (identifiants, classes et attributs et pseudo-classes, balises et
/// pseudo-éléments), lue simplement ; `:where(…)` ne compte pas.
pub fn specificity(sel: &str) -> (u32, u32, u32) {
    let b = sel.as_bytes();
    let (mut a, mut c, mut t) = (0, 0, 0);
    let mut i = 0;
    let mut start = true;
    while i < b.len() {
        match b[i] {
            b'#' => {
                a += 1;
                start = false;
            }
            b'.' | b'[' => {
                c += 1;
                start = false;
                if b[i] == b'[' {
                    while i < b.len() && b[i] != b']' {
                        i += 1;
                    }
                }
            }
            b':' if b.get(i + 1) == Some(&b':') => {
                t += 1;
                i += 1;
                start = false;
            }
            b':' => {
                if sel[i..].starts_with(":where(") {
                    let mut depth = 0;
                    while i < b.len() {
                        match b[i] {
                            b'(' => depth += 1,
                            b')' => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                        i += 1;
                    }
                } else {
                    c += 1;
                }
                start = false;
            }
            b' ' | b'>' | b'+' | b'~' | b',' => start = true,
            x if start && (x.is_ascii_alphabetic() || x == b'*') => {
                if x != b'*' {
                    t += 1;
                }
                start = false;
            }
            _ => {}
        }
        i += 1;
    }
    (a, c, t)
}

/// Tailles du style pour chaque largeur où elles sont écrites (ordinateur d'abord).
pub fn sizes(site: &Site, class: &str) -> Vec<String> {
    media_order(site)
        .iter()
        .filter_map(|m| value(site, class, m.as_deref(), "font-size"))
        .map(|s| s.trim_end_matches("px").to_string())
        .collect()
}

/// Largeurs du site dans l'ordre de la cascade : ordinateur, puis « jusqu'à » de la plus large à
/// la plus étroite, puis « à partir de » de la plus étroite à la plus large.
pub fn media_order(site: &Site) -> Vec<Option<String>> {
    let mut max: Vec<u32> = site
        .breakpoints
        .iter()
        .filter_map(|b| b.max_width)
        .collect();
    max.sort_unstable_by(|a, b| b.cmp(a));
    let mut min: Vec<u32> = site
        .breakpoints
        .iter()
        .filter(|b| b.max_width.is_none())
        .filter_map(|b| b.min_width)
        .collect();
    min.sort_unstable();
    let mut v = vec![None];
    v.extend(max.into_iter().map(|w| Some(format!("(max-width: {w}px)"))));
    v.extend(min.into_iter().map(|w| Some(format!("(min-width: {w}px)"))));
    v
}

fn rank_of(order: &[Option<String>], media: Option<&str>) -> usize {
    order
        .iter()
        .position(|m| m.as_deref() == media)
        .unwrap_or(order.len())
}

fn decl(prop: &str, value: &str) -> Decl {
    Decl {
        prop: prop.to_string(),
        value: value.to_string(),
        important: false,
    }
}

fn index_of(site: &Site, rule: &StyleRule) -> Option<usize> {
    crate::style::rule_index(site, rule.id.as_deref()?).ok()
}

/// Création d'un style : registre, règles à la fin de la feuille (normal puis chaque largeur).
pub fn create(site: &Site, name: &str, values: &ByMedia) -> (String, Vec<Command>) {
    let name = free_name(site, name);
    let class = free_class(site, &name);
    let mut styles = site.settings.text_styles.clone();
    styles.push(TextStyle {
        class: class.clone(),
        name,
    });
    let mut cmds = vec![Command::SetTextStyles { styles }];
    let mut n = site.stylesheet.as_ref().map(|s| s.items.len()).unwrap_or(0);
    let mut taken = site.node_ids();
    let order = media_order(site);
    let mut sorted: Vec<_> = values.iter().collect();
    sorted.sort_by_key(|(m, _)| rank_of(&order, m.as_deref()));
    for (media, list) in sorted {
        let decls: Vec<Decl> = list
            .iter()
            .filter(|(p, v)| PROPS.contains(&p.as_str()) && !v.trim().is_empty())
            .map(|(p, v)| decl(p, v))
            .collect();
        if decls.is_empty() {
            continue;
        }
        let id = revel_model::ids::fresh(&taken);
        taken.insert(id.clone());
        cmds.push(Command::InsertStyle {
            index: n,
            item: StyleItem::Rule(StyleRule {
                id: Some(id),
                selector: format!(".{class}"),
                media: media.clone(),
                decls,
            }),
        });
        n += 1;
    }
    (class, cmds)
}

/// Valeurs du style changées à la largeur `media` (`None` : valeur retirée). Une règle de largeur
/// nouvelle est placée parmi celles du style, à son rang dans la cascade, pour que les réglages
/// propres des calques, écrits après le style, l'emportent toujours.
pub fn set(
    site: &Site,
    class: &str,
    media: Option<&str>,
    list: &[(String, Option<String>)],
) -> Vec<Command> {
    let rules = rules_of(site, class);
    let list: Vec<(String, Option<String>)> = list
        .iter()
        .filter(|(p, _)| PROPS.contains(&p.as_str()))
        .cloned()
        .collect();
    if let Some(rule) = rules
        .iter()
        .rev()
        .find(|r| r.media.as_deref() == media)
        .copied()
    {
        // Règle vidée : retirée.
        if let Some(id) = &rule.id
            && list.iter().all(|(_, v)| v.is_none())
            && rule
                .decls
                .iter()
                .all(|d| list.iter().any(|(p, _)| *p == d.prop))
        {
            return vec![Command::RemoveRule { rule: id.clone() }];
        }
        return crate::style::style_command(
            Some(rule.clone()),
            rule.selector.clone(),
            rule.media.clone(),
            list,
        )
        .into_iter()
        .collect();
    }
    let decls: Vec<Decl> = list
        .iter()
        .filter_map(|(p, v)| {
            v.as_deref()
                .filter(|v| !v.trim().is_empty())
                .map(|v| decl(p, v))
        })
        .collect();
    if decls.is_empty() {
        return Vec::new();
    }
    let order = media_order(site);
    let rank = rank_of(&order, media);
    let end = site.stylesheet.as_ref().map(|s| s.items.len()).unwrap_or(0);
    // Après la dernière règle du style de rang inférieur ou égal ; sinon avant la première.
    let index = rules
        .iter()
        .filter(|r| rank_of(&order, r.media.as_deref()) <= rank)
        .filter_map(|r| index_of(site, r))
        .max()
        .map(|i| i + 1)
        .or_else(|| rules.iter().filter_map(|r| index_of(site, r)).min())
        .unwrap_or(end);
    let id = revel_model::ids::fresh(&site.node_ids());
    vec![Command::InsertStyle {
        index,
        item: StyleItem::Rule(StyleRule {
            id: Some(id),
            selector: format!(".{class}"),
            media: media.map(str::to_string),
            decls,
        }),
    }]
}

/// Style renommé (la classe ne change pas).
/// Nom déjà porté par un autre style que `except` (casse et espaces de bord ignorés).
pub fn name_taken(site: &Site, name: &str, except: Option<&str>) -> bool {
    let n = name.trim().to_lowercase();
    site.settings
        .text_styles
        .iter()
        .any(|t| Some(t.class.as_str()) != except && t.name.trim().to_lowercase() == n)
}

/// `name`, numéroté s'il est déjà pris (« Body 2 »).
pub fn free_name(site: &Site, name: &str) -> String {
    let base = name.trim().to_string();
    let mut n = base.clone();
    let mut k = 2;
    while name_taken(site, &n, None) {
        n = format!("{base} {k}");
        k += 1;
    }
    n
}

/// Nom changé ; refusé (`None`) s'il est vide ou porté par un autre style.
pub fn rename(site: &Site, class: &str, name: &str) -> Option<Command> {
    if name.trim().is_empty() || name_taken(site, name, Some(class)) {
        return None;
    }
    let mut styles = site.settings.text_styles.clone();
    let t = styles.iter_mut().find(|t| t.class == class)?;
    t.name = name.trim().to_string();
    Some(Command::SetTextStyles { styles })
}

/// Style dupliqué : mêmes valeurs à chaque largeur, nom donné.
pub fn duplicate(site: &Site, class: &str, name: &str) -> (String, Vec<Command>) {
    create(site, name, &values_of(site, class))
}

/// Valeurs écrites du style, par largeur.
pub fn values_of(site: &Site, class: &str) -> ByMedia {
    let mut out: ByMedia = Vec::new();
    for r in rules_of(site, class) {
        let list: Vec<(String, String)> = r
            .decls
            .iter()
            .map(|d| (d.prop.clone(), d.value.clone()))
            .collect();
        match out.iter_mut().find(|(m, _)| *m == r.media) {
            Some((_, l)) => {
                for (p, v) in list {
                    l.retain(|(q, _)| *q != p);
                    l.push((p, v));
                }
            }
            None => out.push((r.media.clone(), list)),
        }
    }
    out
}

/// Style retiré : registre, règles, et sa classe ôtée des éléments qui la portaient.
pub fn delete(site: &Site, class: &str) -> Vec<Command> {
    let mut cmds = vec![Command::SetTextStyles {
        styles: site
            .settings
            .text_styles
            .iter()
            .filter(|t| t.class != class)
            .cloned()
            .collect(),
    }];
    match crate::classes::remove_commands(site, class) {
        Ok(more) => cmds.extend(more),
        Err(_) => {
            for r in rules_of(site, class) {
                if let Some(id) = &r.id {
                    cmds.push(Command::RemoveRule { rule: id.clone() });
                }
            }
        }
    }
    cmds
}

/// Éléments du site qui suivent le style.
pub fn uses(site: &Site, class: &str) -> usize {
    crate::classes::inventory(site)
        .into_iter()
        .find(|i| i.name == class)
        .map(|i| i.uses.len())
        .unwrap_or(0)
}

/// Classes écrites d'un élément (liste littérale, conditions comprises).
fn raw_classes(node: &Node) -> String {
    crate::classes::node_classes(node)
        .map(|(v, _)| v)
        .unwrap_or_default()
}

/// Classes d'un élément (mots valides de sa liste).
pub fn node_classes(node: &Node) -> Vec<String> {
    raw_classes(node)
        .split_whitespace()
        .filter(|c| crate::classes::valid_name(c))
        .map(str::to_string)
        .collect()
}

/// Liste de classes avec le style `class` à la place de celui suivi (aucun avec `None`). La
/// classe du style se place avant les classes posées selon un champ.
pub fn with_style(site: &Site, raw: &str, class: Option<&str>) -> Option<String> {
    let mut words: Vec<&str> = raw
        .split_whitespace()
        .filter(|w| !is_style(site, w))
        .collect();
    if let Some(c) = class {
        let at = words
            .iter()
            .position(|w| w.starts_with("{%") || w.starts_with("{{"))
            .unwrap_or(words.len());
        words.insert(at, c);
    }
    let v = words.join(" ");
    (!v.trim().is_empty()).then_some(v)
}

/// Commande qui pose la liste de classes `value` sur l'élément.
pub fn class_command(at: &Target, node: &Node, value: Option<String>) -> Option<Command> {
    match node {
        Node::Element { .. } | Node::Use { .. } => Some(match value {
            Some(v) => Command::SetAttr {
                at: at.clone(),
                name: "class".into(),
                value: Some(v),
            },
            None => Command::RemoveAttr {
                at: at.clone(),
                name: "class".into(),
            },
        }),
        Node::Image(img) => {
            let mut image = img.clone();
            image.class = value.map(|v| crate::classes::quoted(&v));
            Some(Command::SetImage {
                at: at.clone(),
                image,
            })
        }
        _ => None,
    }
}

/// Classes propres à l'élément : portées par lui seul, hors styles de texte.
pub fn own_classes(site: &Site, at: &Target) -> Vec<String> {
    let Ok(node) = crate::address::node(site, at) else {
        return Vec::new();
    };
    let mine = node_classes(node);
    crate::classes::inventory(site)
        .into_iter()
        .filter(|i| mine.contains(&i.name) && !is_style(site, &i.name))
        .filter(|i| i.uses.len() == 1 && i.uses[0].at == *at)
        .map(|i| i.name)
        .collect()
}

/// Sélecteur fait seulement de classes (`.a`, `.a.b`), sans état : ses classes.
fn compound(sel: &str) -> Option<Vec<String>> {
    let s = sel.trim();
    if !s.starts_with('.') || s.contains([' ', '>', '+', '~', ',', ':', '[', '#', '*']) {
        return None;
    }
    let v: Vec<String> = s[1..].split('.').map(str::to_string).collect();
    v.iter().all(|c| crate::classes::valid_name(c)).then_some(v)
}

/// Règles propres à l'élément, état normal : toutes leurs classes sont sur lui, l'une au moins
/// lui est propre.
fn own_rules<'a>(site: &'a Site, at: &Target) -> Vec<&'a StyleRule> {
    let Ok(node) = crate::address::node(site, at) else {
        return Vec::new();
    };
    let mine = node_classes(node);
    let own = own_classes(site, at);
    site.style_rules()
        .filter(|r| {
            compound(&r.selector).is_some_and(|cs| {
                cs.iter().all(|c| mine.contains(c)) && cs.iter().any(|c| own.contains(c))
            })
        })
        .collect()
}

/// Valeurs de texte réglées sur l'élément lui-même (règles propres), par largeur.
pub fn own_values(site: &Site, at: &Target) -> ByMedia {
    let mut out: ByMedia = Vec::new();
    for r in own_rules(site, at) {
        let list: Vec<(String, String)> = r
            .decls
            .iter()
            .filter(|d| PROPS.contains(&d.prop.as_str()))
            .map(|d| (d.prop.clone(), d.value.clone()))
            .collect();
        if list.is_empty() {
            continue;
        }
        match out.iter_mut().find(|(m, _)| *m == r.media) {
            Some((_, l)) => {
                for (p, v) in list {
                    l.retain(|(q, _)| *q != p);
                    l.push((p, v));
                }
            }
            None => out.push((r.media.clone(), list)),
        }
    }
    out
}

/// Valeurs de texte que la feuille donne à l'élément, par largeur : pour chaque propriété, la
/// règle la plus précise (nombre de classes) puis la dernière, parmi les règles d'état normal
/// faites de ses classes (hors styles de texte) ou de sa balise seule.
pub fn layer_values(site: &Site, at: &Target) -> ByMedia {
    let Ok(node) = crate::address::node(site, at) else {
        return Vec::new();
    };
    let mine = without_styles(site, &node_classes(node));
    let tag = match node {
        Node::Element { tag, .. } => tag.clone(),
        Node::Image(_) => "img".into(),
        _ => String::new(),
    };
    let mut out: ByMedia = Vec::new();
    for media in media_order(site) {
        let mut best: Vec<(String, (usize, usize), String)> = Vec::new();
        for (i, r) in site.style_rules().enumerate() {
            if r.media != media {
                continue;
            }
            let weight = match compound(&r.selector) {
                Some(cs) if cs.iter().all(|c| mine.contains(c)) => cs.len(),
                None if !tag.is_empty() && r.selector.trim() == tag => 0,
                _ => continue,
            };
            for d in &r.decls {
                if !PROPS.contains(&d.prop.as_str()) {
                    continue;
                }
                let k = (weight, i);
                match best.iter_mut().find(|(p, _, _)| *p == d.prop) {
                    Some(b) if b.1 <= k => {
                        b.1 = k;
                        b.2 = d.value.clone();
                    }
                    Some(_) => {}
                    None => best.push((d.prop.clone(), k, d.value.clone())),
                }
            }
        }
        if !best.is_empty() {
            out.push((media, best.into_iter().map(|(p, _, v)| (p, v)).collect()));
        }
    }
    out
}

/// Commandes appliquées à une copie du site, une étape après l'autre (chaque étape calculée sur
/// le site déjà modifié par les précédentes).
fn steps(
    site: &Site,
    f: impl FnOnce(&mut dyn FnMut(&dyn Fn(&Site) -> Vec<Command>)),
) -> Vec<Command> {
    let mut tmp = site.clone();
    let mut out = Vec::new();
    let mut run = |g: &dyn Fn(&Site) -> Vec<Command>| {
        let cmds = g(&tmp);
        for c in &cmds {
            if crate::apply(&mut tmp, c).is_err() {
                return;
            }
        }
        out.extend(cmds);
    };
    f(&mut run);
    out
}

/// L'élément suit le style `class` (`None` : plus aucun). Suivre un style retire les valeurs de
/// texte réglées sur l'élément lui-même ; ses règles propres d'une seule classe passent après
/// celles du style, pour que ses réglages suivants l'emportent sur lui.
pub fn apply(site: &Site, at: &Target, class: Option<&str>) -> Vec<Command> {
    let Ok(node) = crate::address::node(site, at) else {
        return Vec::new();
    };
    let mut cmds: Vec<Command> =
        class_command(at, node, with_style(site, &raw_classes(node), class))
            .into_iter()
            .collect();
    let Some(class) = class else {
        return cmds;
    };
    let style_end = rules_of(site, class)
        .iter()
        .filter_map(|r| index_of(site, r))
        .max();
    let own = own_classes(site, at);
    let mut moved: Vec<(usize, StyleRule)> = Vec::new();
    for r in own_rules(site, at) {
        let cleared: Vec<Decl> = r
            .decls
            .iter()
            .filter(|d| !PROPS.contains(&d.prop.as_str()))
            .cloned()
            .collect();
        let single = compound(&r.selector).is_some_and(|cs| cs.len() == 1 && own.contains(&cs[0]));
        let idx = index_of(site, r);
        let before = matches!((idx, style_end), (Some(i), Some(e)) if i < e);
        if single && before {
            let mut nr = r.clone();
            nr.decls = cleared;
            moved.push((idx.unwrap_or_default(), nr));
            continue;
        }
        if cleared.len() == r.decls.len() {
            continue;
        }
        match &r.id {
            Some(id) if cleared.is_empty() => cmds.push(Command::RemoveRule { rule: id.clone() }),
            _ => cmds.extend(crate::style::style_command(
                Some((*r).clone()),
                r.selector.clone(),
                r.media.clone(),
                r.decls
                    .iter()
                    .filter(|d| PROPS.contains(&d.prop.as_str()))
                    .map(|d| (d.prop.clone(), None))
                    .collect(),
            )),
        }
    }
    if let Some(end) = style_end
        && !moved.is_empty()
    {
        moved.sort_by_key(|(i, _)| *i);
        for (i, _) in moved.iter().rev() {
            cmds.push(Command::RemoveStyleAt { index: *i });
        }
        let below = moved.iter().filter(|(i, _)| *i < end).count();
        let mut at_index = end + 1 - below;
        for (_, r) in moved {
            if r.decls.is_empty() {
                continue;
            }
            cmds.push(Command::InsertStyle {
                index: at_index,
                item: StyleItem::Rule(r),
            });
            at_index += 1;
        }
    }
    cmds
}

/// Le style prend les valeurs de texte réglées sur l'élément ; l'élément le suit, sans valeur
/// propre.
pub fn update_from(site: &Site, at: &Target, class: &str) -> Vec<Command> {
    let vals = own_values(site, at);
    let at = at.clone();
    let class = class.to_string();
    steps(site, |run| {
        for (m, list) in &vals {
            let list: Vec<(String, Option<String>)> = list
                .iter()
                .map(|(p, v)| (p.clone(), Some(v.clone())))
                .collect();
            let m = m.clone();
            let c = class.clone();
            run(&move |s: &Site| set(s, &c, m.as_deref(), &list));
        }
        let c = class.clone();
        run(&move |s: &Site| apply(s, &at, Some(&c)));
    })
}

/// Nouveau style d'après l'élément : ses valeurs de texte (plus `base`, valeurs effectives à
/// l'ordinateur pour ce que la feuille ne donne pas) ; l'élément le suit aussitôt.
pub fn create_from(
    site: &Site,
    at: &Target,
    name: &str,
    base: &[(String, String)],
) -> (String, Vec<Command>) {
    let mut vals = layer_values(site, at);
    // La couleur n'est prise que si l'élément la règle lui-même.
    let own_color = own_values(site, at)
        .iter()
        .any(|(_, l)| l.iter().any(|(p, _)| p == "color"));
    if !own_color {
        for (_, l) in vals.iter_mut() {
            l.retain(|(p, _)| p != "color");
        }
        vals.retain(|(_, l)| !l.is_empty());
    }
    match vals.iter_mut().find(|(m, _)| m.is_none()) {
        Some((_, l)) => {
            for (p, v) in base {
                if p != "color" && !l.iter().any(|(q, _)| q == p) {
                    l.push((p.clone(), v.clone()));
                }
            }
        }
        None => {
            let l: Vec<(String, String)> =
                base.iter().filter(|(p, _)| p != "color").cloned().collect();
            if !l.is_empty() {
                vals.insert(0, (None, l));
            }
        }
    }
    let (class, made) = create(site, name, &vals);
    let at = at.clone();
    let c = class.clone();
    let cmds = steps(site, |run| {
        run(&move |_| made.clone());
        run(&move |s: &Site| apply(s, &at, Some(&c)));
    });
    (class, cmds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::Owner;
    use revel_model::{Attr, Stylesheet};

    fn el(id: &str, class: &str) -> Node {
        Node::Element {
            id: Some(id.into()),
            tag: "p".into(),
            attrs: vec![Attr {
                name: "class".into(),
                value: Some(class.into()),
                when: None,
            }],
            children: vec![],
        }
    }

    fn rule(id: &str, sel: &str, media: Option<&str>, decls: &[(&str, &str)]) -> StyleItem {
        StyleItem::Rule(StyleRule {
            id: Some(id.into()),
            selector: sel.into(),
            media: media.map(str::to_string),
            decls: decls.iter().map(|(p, v)| decl(p, v)).collect(),
        })
    }

    const MOBILE: &str = "(max-width: 767px)";

    /// Deux paragraphes de même classe partagée ; le second a aussi sa classe propre, réglée
    /// avant que le style n'existe.
    fn site() -> Site {
        let mut s = Site::new("a", "fr");
        let mut p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        p.body = vec![el("a", "lead"), el("b", "lead intro")];
        s.pages.push(p);
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule(
                    "r1",
                    ".lead",
                    None,
                    &[("font-size", "20px"), ("margin", "0")],
                ),
                rule(
                    "r2",
                    ".intro",
                    None,
                    &[("font-size", "24px"), ("color", "red"), ("padding", "4px")],
                ),
                rule("r3", ".intro", Some(MOBILE), &[("font-size", "18px")]),
            ],
        });
        s
    }

    fn at(id: &str) -> Target {
        Target {
            owner: Owner::Page("index".into()),
            node: id.into(),
        }
    }

    fn run(s: &mut Site, cmds: Vec<Command>) {
        crate::apply(s, &Command::Batch { commands: cmds }).unwrap();
    }

    fn class_of(s: &Site, id: &str) -> String {
        node_classes(crate::address::node(s, &at(id)).unwrap()).join(" ")
    }

    fn order(s: &Site) -> Vec<String> {
        s.style_rules()
            .map(|r| {
                format!(
                    "{}{}",
                    r.selector,
                    r.media.as_deref().map(|_| "@m").unwrap_or("")
                )
            })
            .collect()
    }

    #[test]
    fn style_cree_renomme_retire() {
        let mut s = site();
        let (class, cmds) = create(
            &s,
            "Titre 1",
            &vec![
                (
                    Some(MOBILE.into()),
                    vec![("font-size".into(), "40px".into())],
                ),
                (
                    None,
                    vec![
                        ("font-size".into(), "56px".into()),
                        ("margin".into(), "0".into()),
                    ],
                ),
            ],
        );
        assert_eq!(class, "ts-titre-1");
        run(&mut s, cmds);
        assert_eq!(
            sizes(&s, &class),
            vec!["56", "40"],
            "ordinateur avant mobile"
        );
        assert_eq!(
            rules_of(&s, &class)[0].decls.len(),
            1,
            "propriété hors du style ignorée"
        );
        assert_eq!(
            effective(&s, &class, Some("(max-width: 991px)"), "font-size")
                .unwrap()
                .0,
            "56px"
        );
        assert_eq!(
            style_of(&s, &["x".into(), class.clone()]).unwrap().name,
            "Titre 1"
        );
        assert_eq!(free_class(&s, "Titre 1"), "ts-titre-1-2");
        assert_eq!(specificity(".a.b:hover"), (0, 3, 0));
        assert_eq!(specificity("h1"), (0, 0, 1));
        assert_eq!(specificity(".carte p::before"), (0, 1, 2));
        assert_eq!(specificity(":where(.a) #x"), (1, 0, 0));
        let (_, i) = effective_at(&s, &class, Some(MOBILE), "font-size").unwrap();
        assert!(i > 0);
        let c = rename(&s, &class, "Grand titre").unwrap();
        crate::apply(&mut s, &c).unwrap();
        assert_eq!(s.settings.text_styles[0].name, "Grand titre");
        // Noms uniques : un nom pris (casse ignorée) refusé au renommage, numéroté à la création.
        assert!(name_taken(&s, " grand TITRE ", None));
        assert!(!name_taken(&s, "Grand titre", Some(&class)));
        assert!(rename(&s, &class, "").is_none());
        let (c2, cmds) = create(&s, "Grand titre", &vec![]);
        run(&mut s, cmds);
        assert_eq!(s.settings.text_styles[1].name, "Grand titre 2");
        assert!(rename(&s, &c2, "grand titre").is_none());
        assert_eq!(free_name(&s, "Grand titre"), "Grand titre 3");
        let commands = delete(&s, &c2);
        run(&mut s, commands);
        // Largeur ajoutée : entre la base et le mobile.
        let tab = "(max-width: 991px)";
        let c = set(
            &s,
            &class,
            Some(tab),
            &[("font-size".into(), Some("48px".into()))],
        );
        run(&mut s, c);
        assert_eq!(sizes(&s, &class), vec!["56", "48", "40"]);
        let medias: Vec<_> = rules_of(&s, &class)
            .iter()
            .map(|r| r.media.clone())
            .collect();
        assert_eq!(medias, vec![None, Some(tab.into()), Some(MOBILE.into())]);
        // Valeur retirée d'une règle qui n'a qu'elle : règle retirée.
        let c = set(&s, &class, Some(tab), &[("font-size".into(), None)]);
        run(&mut s, c);
        assert_eq!(rules_of(&s, &class).len(), 2);
        // Suivi puis retiré : la classe quitte les éléments.
        let c = apply(&s, &at("a"), Some(&class));
        run(&mut s, c);
        assert_eq!(uses(&s, &class), 1);
        let commands = delete(&s, &class);
        run(&mut s, commands);
        assert!(s.settings.text_styles.is_empty() && rules_of(&s, &class).is_empty());
        assert_eq!(class_of(&s, "a"), "lead");
    }

    /// Suivre un style : valeurs propres de texte retirées, règles propres passées après le style
    /// (un réglage suivant l'emporte), classes partagées intactes.
    #[test]
    fn suivre_un_style() {
        let mut s = site();
        let (class, cmds) = create(
            &s,
            "Corps",
            &vec![(None, vec![("font-size".into(), "17px".into())])],
        );
        run(&mut s, cmds);
        assert_eq!(own_classes(&s, &at("b")), vec!["intro".to_string()]);
        let c = apply(&s, &at("b"), Some(&class));
        run(&mut s, c);
        assert_eq!(class_of(&s, "b"), "lead intro ts-corps");
        assert_eq!(
            order(&s),
            vec![".lead", ".ts-corps", ".intro"],
            "mobile vidé et retiré"
        );
        let intro = s.style_rules().find(|r| r.selector == ".intro").unwrap();
        assert_eq!(
            intro
                .decls
                .iter()
                .map(|d| d.prop.as_str())
                .collect::<Vec<_>>(),
            vec!["padding"]
        );
        assert_eq!(
            s.style_rules()
                .find(|r| r.selector == ".lead")
                .unwrap()
                .decls
                .len(),
            2
        );
        // Autre style : l'ancien quitte l'élément ; aucun : plus de classe de style.
        let (c2, cmds) = create(
            &s,
            "Petit",
            &vec![(None, vec![("font-size".into(), "14px".into())])],
        );
        run(&mut s, cmds);
        let c = apply(&s, &at("b"), Some(&c2));
        run(&mut s, c);
        assert_eq!(class_of(&s, "b"), "lead intro ts-petit");
        assert_eq!(order(&s).last().unwrap(), ".intro");
        let c = apply(&s, &at("b"), None);
        run(&mut s, c);
        assert_eq!(class_of(&s, "b"), "lead intro");
        assert_eq!(
            without_styles(&s, &["x".into(), c2.clone()]),
            vec!["x".to_string()]
        );
    }

    /// Nouveau style d'après un calque : valeurs de la feuille (règle la plus précise, par
    /// largeur), couleur prise parce que le calque la règle ; le calque le suit sans rien changer.
    #[test]
    fn style_d_apres_un_calque() {
        let mut s = site();
        let (class, cmds) = create_from(
            &s,
            &at("b"),
            "Intro",
            &[("font-family".into(), "Inter".into())],
        );
        run(&mut s, cmds);
        assert_eq!(
            value(&s, &class, None, "font-size").as_deref(),
            Some("24px")
        );
        assert_eq!(value(&s, &class, None, "color").as_deref(), Some("red"));
        assert_eq!(
            value(&s, &class, None, "font-family").as_deref(),
            Some("Inter")
        );
        assert_eq!(
            value(&s, &class, Some(MOBILE), "font-size").as_deref(),
            Some("18px")
        );
        assert_eq!(class_of(&s, "b"), "lead intro ts-intro");
        assert!(own_values(&s, &at("b")).is_empty());
        // Sans couleur propre : pas de couleur dans le style.
        let (c2, cmds) = create_from(&s, &at("a"), "Lead", &[]);
        run(&mut s, cmds);
        assert_eq!(value(&s, &c2, None, "font-size").as_deref(), Some("20px"));
        assert!(value(&s, &c2, None, "color").is_none());
    }

    /// « Mettre à jour le style avec ces valeurs » : valeurs propres passées au style.
    #[test]
    fn mise_a_jour_depuis_un_calque() {
        let mut s = site();
        let (class, cmds) = create(
            &s,
            "Corps",
            &vec![(None, vec![("font-size".into(), "17px".into())])],
        );
        run(&mut s, cmds);
        // Classe déjà suivie, réglage propre écrit ensuite (comme le panneau).
        let mut cmds = apply(&s, &at("a"), Some(&class));
        cmds.push(Command::AddRule {
            selector: ".lead.lead-2".into(),
            media: None,
            decls: vec![],
        });
        run(&mut s, cmds);
        let n = crate::address::node(&s, &at("a")).unwrap().clone();
        run(
            &mut s,
            vec![class_command(&at("a"), &n, Some(format!("lead lead-2 {class}"))).unwrap()],
        );
        run(
            &mut s,
            vec![Command::AddRule {
                selector: ".lead-2".into(),
                media: Some(MOBILE.into()),
                decls: vec![decl("font-size", "15px")],
            }],
        );
        assert_eq!(own_values(&s, &at("a")).len(), 1);
        let c = update_from(&s, &at("a"), &class);
        run(&mut s, c);
        assert_eq!(
            value(&s, &class, Some(MOBILE), "font-size").as_deref(),
            Some("15px")
        );
        assert!(own_values(&s, &at("a")).is_empty());
        assert_eq!(values_of(&s, &class).len(), 2);
    }
}
