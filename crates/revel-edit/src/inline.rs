//! Texte mis en forme modifié d'un bloc (D-72) : un élément qui ne contient que du texte et des
//! éléments de mise en forme (`strong`, `em`, `u`, `a`, `span`, `br`…) se modifie comme un seul
//! texte, sur la page comme dans le panneau. Le contenu modifié revient en morceaux
//! ([`Piece`]) ; les éléments déjà présents gardent leur identifiant, leurs classes et leurs autres
//! attributs.

use std::collections::{HashMap, HashSet};

use revel_model::ids::{node_id, walk};
use revel_model::{Attr, Node, Site};
use serde::{Deserialize, Serialize};

use crate::EditError;
use crate::address::{self, Target};
use crate::command::Command;

/// Balises de mise en forme modifiables avec le texte.
pub const INLINE_TAGS: &[&str] = &[
    "strong", "b", "em", "i", "u", "a", "span", "br", "small", "sup", "sub", "mark", "s", "code",
];

/// Morceau d'un texte mis en forme : texte, ou élément de mise en forme (`id` : élément déjà
/// présent, repris tel quel avec ses attributs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Piece {
    Text {
        text: String,
    },
    Element {
        tag: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        /// Classes d'un élément nouveau (un élément repris garde les siennes).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        class: Option<String>,
        /// Adresse et cible d'un lien (reprises aussi pour un lien existant : la barre de mise
        /// en forme les modifie).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        href: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
        /// Réglages de texte posés sur cette partie pendant la modification (D-233) :
        /// `propriété:valeur;…`, valeur vide : réglage retiré. Écrits dans la règle de sa classe
        /// propre (créée au besoin), au point de rupture choisi.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        css: Option<String>,
        /// Style de texte choisi pour cette partie (classe ; vide : aucun style).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text_style: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        children: Vec<Piece>,
    },
}

impl Piece {
    /// Élément de mise en forme sans réglage (essais, conversions).
    pub fn element(tag: &str, id: Option<&str>, children: Vec<Piece>) -> Self {
        Piece::Element {
            tag: tag.into(),
            id: id.map(str::to_string),
            class: None,
            href: None,
            target: None,
            css: None,
            text_style: None,
            children,
        }
    }
}

/// Attribut sans expression ni condition.
fn plain_attr(a: &Attr) -> bool {
    a.when.is_none()
        && !a
            .value
            .as_deref()
            .is_some_and(|v| v.contains("{{") || v.contains("{%"))
}

/// Contenu fait seulement de texte et d'éléments de mise en forme sans expression.
fn inline_only(children: &[Node]) -> bool {
    children.iter().all(|c| match c {
        Node::Text { .. } => true,
        Node::Element {
            tag,
            attrs,
            children,
            ..
        } => {
            INLINE_TAGS.contains(&tag.to_ascii_lowercase().as_str())
                && attrs.iter().all(plain_attr)
                && inline_only(children)
        }
        _ => false,
    })
}

/// Élément modifiable d'un bloc : du texte et au moins un élément de mise en forme.
pub fn is_rich_host(n: &Node) -> bool {
    match n {
        Node::Element { children, .. } => {
            children.iter().any(|c| matches!(c, Node::Element { .. }))
                && children.iter().any(|c| match c {
                    Node::Text { text } => !text.trim().is_empty(),
                    Node::Element { children, .. } => !children.is_empty(),
                    _ => false,
                })
                && inline_only(children)
        }
        _ => false,
    }
}

/// Texte mis en forme (D-233) : élément modifiable d'un bloc qui est un texte : du texte écrit
/// directement dedans, ou une mise en forme autre qu'un lien (`<h1><strong>…</strong></h1>`) ; un
/// élément fait seulement de liens (menu, liste de liens) n'en est pas un, ses liens restent des
/// calques.
pub fn is_text_host(n: &Node) -> bool {
    is_rich_host(n)
        && match n {
            Node::Element { children, .. } => children.iter().any(|c| match c {
                Node::Text { text } => !text.trim().is_empty(),
                Node::Element { tag, .. } => {
                    !matches!(tag.to_ascii_lowercase().as_str(), "a" | "br")
                }
                _ => false,
            }),
            _ => false,
        }
}

/// Identifiants des éléments du site modifiables d'un bloc (envoyés au canevas).
pub fn rich_hosts(site: &Site) -> Vec<String> {
    let mut out = Vec::new();
    for (_, _, body) in site.owners() {
        walk(body, &mut |n| {
            if is_rich_host(n)
                && let Some(id) = node_id(n)
            {
                out.push(id.to_string());
            }
        });
    }
    out
}

/// Texte de tous les nœuds texte (typographie de la source).
fn text_of(nodes: &[Node], out: &mut String) {
    for n in nodes {
        match n {
            Node::Text { text } => out.push_str(text),
            Node::Element { children, .. } => text_of(children, out),
            _ => {}
        }
    }
}

/// Éléments du contenu actuel, par identifiant : balise, attributs et contenu.
fn elements_of(nodes: &[Node], out: &mut HashMap<String, (String, Vec<Attr>, Vec<Node>)>) {
    for n in nodes {
        if let Node::Element {
            id,
            tag,
            attrs,
            children,
        } = n
        {
            if let Some(id) = id {
                out.insert(
                    id.clone(),
                    (tag.to_ascii_lowercase(), attrs.clone(), children.clone()),
                );
            }
            elements_of(children, out);
        }
    }
}

struct Build<'a> {
    old: HashMap<String, (String, Vec<Attr>, Vec<Node>)>,
    used: HashSet<String>,
    taken: HashSet<String>,
    source: &'a str,
    typo: bool,
    /// Parties réglées pendant la modification : identifiant, réglages, style de texte.
    styled: Vec<Styled>,
}

/// Partie réglée : identifiant de l'élément, réglages (`None` : retiré), style de texte choisi.
type Styled = (String, Vec<(String, Option<String>)>, Option<String>);

/// Réglages d'une partie (`font-size:56px;color:` → [(font-size, 56px), (color, retiré)]).
fn parse_css(css: &str) -> Vec<(String, Option<String>)> {
    css.split(';')
        .filter_map(|d| {
            let (p, v) = d.split_once(':')?;
            let p = p.trim().to_ascii_lowercase();
            if p.is_empty() || !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                return None;
            }
            let v = v.trim();
            Some((p, (!v.is_empty()).then(|| v.to_string())))
        })
        .collect()
}

impl Build<'_> {
    fn nodes(&mut self, pieces: &[Piece]) -> Vec<Node> {
        let mut out: Vec<Node> = Vec::new();
        for p in pieces {
            match p {
                Piece::Text { text } => {
                    let t = if self.typo {
                        crate::canvas::untypo(text, self.source)
                    } else {
                        text.clone()
                    };
                    if t.is_empty() {
                        continue;
                    }
                    // Textes voisins réunis (comme dans la page).
                    if let Some(Node::Text { text: prev }) = out.last_mut() {
                        prev.push_str(&t);
                    } else {
                        out.push(Node::Text { text: t });
                    }
                }
                Piece::Element {
                    tag,
                    id,
                    class,
                    href,
                    target,
                    css,
                    text_style,
                    children,
                } => {
                    let tag = match tag.to_ascii_lowercase().as_str() {
                        "b" => "strong".to_string(),
                        "strike" | "del" => "s".to_string(),
                        "i" => "em".to_string(),
                        t => t.to_string(),
                    };
                    if !INLINE_TAGS.contains(&tag.as_str()) {
                        // Balise inconnue : son texte seul.
                        let inner = self.nodes(children);
                        for n in inner {
                            match (n, out.last_mut()) {
                                (Node::Text { text }, Some(Node::Text { text: prev })) => {
                                    prev.push_str(&text)
                                }
                                (n, _) => out.push(n),
                            }
                        }
                        continue;
                    }
                    // Horloge (D-158) : son texte est l'heure du visiteur, réécrite chaque seconde
                    // dans la page ; le texte écrit dans le document est gardé tel quel.
                    let live = id
                        .as_ref()
                        .and_then(|i| self.old.get(i))
                        .filter(|(t, a, _)| {
                            *t == tag && a.iter().any(|a| a.name == "data-revel-clock")
                        })
                        .map(|(_, _, k)| k.clone());
                    let kids = if tag == "br" {
                        Vec::new()
                    } else if let Some(k) = live {
                        k
                    } else {
                        self.nodes(children)
                    };
                    // Élément vide (texte effacé) : retiré, sauf un retour à la ligne.
                    if kids.is_empty() && tag != "br" {
                        continue;
                    }
                    // Élément repris : même balise, première occurrence (un élément copié dans le
                    // texte reçoit un nouvel identifiant).
                    let reused = id.as_ref().and_then(|i| {
                        let (t, attrs, _) = self.old.get(i)?;
                        (*t == tag && !self.used.contains(i)).then(|| (i.clone(), attrs.clone()))
                    });
                    let (nid, mut attrs) = match reused {
                        Some((i, attrs)) => {
                            self.used.insert(i.clone());
                            (i, attrs)
                        }
                        None => {
                            // Copie d'un élément existant : mêmes attributs, nouvel identifiant.
                            let attrs = id
                                .as_ref()
                                .and_then(|i| self.old.get(i))
                                .filter(|(t, _, _)| *t == tag)
                                .map(|(_, a, _)| a.clone())
                                .unwrap_or_else(|| {
                                    class
                                        .iter()
                                        .filter(|c| !c.trim().is_empty())
                                        .map(|c| Attr {
                                            name: "class".into(),
                                            value: Some(c.trim().to_string()),
                                            when: None,
                                        })
                                        .collect()
                                });
                            let fresh = revel_model::ids::fresh(&self.taken);
                            self.taken.insert(fresh.clone());
                            (fresh, attrs)
                        }
                    };
                    if tag == "a" {
                        set_attr(&mut attrs, "href", href.as_deref());
                        set_attr(&mut attrs, "target", target.as_deref());
                    }
                    let decls = css.as_deref().map(parse_css).unwrap_or_default();
                    if !decls.is_empty() || text_style.is_some() {
                        self.styled.push((nid.clone(), decls, text_style.clone()));
                    }
                    out.push(Node::Element {
                        id: Some(nid),
                        tag,
                        attrs,
                        children: kids,
                    });
                }
            }
        }
        out
    }
}

/// Attribut posé (à sa place s'il existait), ou retiré (`None`).
fn set_attr(attrs: &mut Vec<Attr>, name: &str, value: Option<&str>) {
    match (attrs.iter().position(|a| a.name == name), value) {
        (Some(i), Some(v)) => attrs[i].value = Some(v.to_string()),
        (Some(i), None) => {
            attrs.remove(i);
        }
        (None, Some(v)) => attrs.push(Attr {
            name: name.into(),
            value: Some(v.into()),
            when: None,
        }),
        (None, None) => {}
    }
}

/// Commande qui remplace le contenu de l'élément `at` par `pieces` (`typo` : typographie
/// française de la page, retirée si la source ne l'utilisait pas). `None` : contenu inchangé.
pub fn set_inline(
    site: &Site,
    at: &Target,
    pieces: &[Piece],
    typo: bool,
) -> Result<Option<Command>, EditError> {
    set_inline_at(site, at, pieces, typo, None)
}

/// La même, réglages des parties écrits au point de rupture `media` (D-233).
pub fn set_inline_at(
    site: &Site,
    at: &Target,
    pieces: &[Piece],
    typo: bool,
    media: Option<String>,
) -> Result<Option<Command>, EditError> {
    let node = address::node(site, at)?;
    let Node::Element {
        id,
        tag,
        attrs,
        children,
    } = node
    else {
        return Err(EditError::NotAnElement(at.node.clone()));
    };
    if !inline_only(children) {
        return Err(EditError::WrongKind(at.node.clone()));
    }
    let mut source = String::new();
    text_of(children, &mut source);
    let mut old = HashMap::new();
    elements_of(children, &mut old);
    let mut b = Build {
        old,
        used: HashSet::new(),
        taken: site.node_ids(),
        source: &source,
        typo,
        styled: Vec::new(),
    };
    let mut kids = b.nodes(pieces);
    // Retour à la ligne final laissé par le navigateur : retiré.
    while matches!(kids.last(), Some(Node::Element { tag, .. }) if tag == "br") && kids.len() > 1 {
        kids.pop();
    }
    let rules = part_styles(site, &at.owner, &mut kids, &b.styled, media);
    let dropped: Vec<String> = b
        .old
        .keys()
        .filter(|i| !b.used.contains(*i))
        .cloned()
        .collect();
    let cleanup = orphan_rules(site, &at.owner, &dropped, &kids);
    if kids == *children && rules.is_empty() {
        return Ok(None);
    }
    let (parent, index) = address::locate(site, at)?;
    let replace = Command::Replace {
        parent,
        index,
        node: Node::Element {
            id: id.clone(),
            tag: tag.clone(),
            attrs: attrs.clone(),
            children: kids,
        },
    };
    Ok(Some(batch(replace, rules, cleanup)))
}

/// Commande seule, ou suivie des règles des parties réglées et des règles devenues sans élément.
fn batch(first: Command, rules: Vec<Command>, cleanup: Vec<Command>) -> Command {
    if rules.is_empty() && cleanup.is_empty() {
        return first;
    }
    let mut commands = vec![first];
    commands.extend(rules);
    commands.extend(cleanup);
    Command::Batch { commands }
}

/// Texte simple d'un élément (`parent`, position `index`) remplacé par du texte mis en forme
/// (barre de mise en forme du canevas, D-233) : morceaux convertis en nœuds (nouveaux
/// identifiants), réglages des parties écrits dans leurs règles (point de rupture `media`).
pub fn set_text_pieces(
    site: &Site,
    parent: &crate::address::Parent,
    index: usize,
    pieces: &[Piece],
    typo: bool,
    media: Option<String>,
) -> Result<Option<Command>, EditError> {
    let source = match address::list(site, parent)?.get(index) {
        Some(Node::Text { text }) => text.clone(),
        _ => return Err(EditError::WrongKind(format!("{index}"))),
    };
    let mut b = Build {
        old: HashMap::new(),
        used: HashSet::new(),
        taken: site.node_ids(),
        source: &source,
        typo,
        styled: Vec::new(),
    };
    let mut nodes = b.nodes(pieces);
    while matches!(nodes.last(), Some(Node::Element { tag, .. }) if tag == "br") && nodes.len() > 1
    {
        nodes.pop();
    }
    if nodes.is_empty() {
        return Ok(None);
    }
    let rules = part_styles(site, &parent.owner, &mut nodes, &b.styled, media);
    let mut it = nodes.into_iter();
    let Some(first) = it.next() else {
        return Ok(None);
    };
    if it.len() == 0 && first == (Node::Text { text: source }) && rules.is_empty() {
        return Ok(None);
    }
    let mut commands = vec![Command::Replace {
        parent: parent.clone(),
        index,
        node: first,
    }];
    for (i, node) in it.enumerate() {
        commands.push(Command::Insert {
            parent: parent.clone(),
            index: index + 1 + i,
            node,
        });
    }
    commands.extend(rules);
    Ok(Some(Command::Batch { commands }))
}

/// Nature d'une partie mise en forme, pour nommer sa classe propre (comme le panneau Styles).
fn part_base(tag: &str) -> &'static str {
    match tag {
        "strong" | "b" => "bold-text",
        "em" | "i" => "italic-text",
        "u" => "underline-text",
        "s" => "strike-text",
        "a" => "link",
        "sup" => "superscript",
        "sub" => "subscript",
        "mark" => "highlight",
        "code" => "code-text",
        "small" => "small-text",
        _ => "text-span",
    }
}

/// Classe libre d'après `base` (`text-span`, puis `text-span-2`…).
fn free_class(base: &str, taken: &mut HashSet<String>) -> String {
    let mut n = 1;
    loop {
        let c = if n == 1 {
            base.to_string()
        } else {
            format!("{base}-{n}")
        };
        if taken.insert(c.clone()) {
            return c;
        }
        n += 1;
    }
}

/// Réglages des parties (D-233) : chaque partie réglée reçoit son style de texte et une classe
/// propre (gardée si elle en a déjà une, portée par elle seule), dont la règle prend ses
/// réglages au point de rupture `media`. Classes posées dans `nodes` ; renvoie les commandes
/// des règles.
fn part_styles(
    site: &Site,
    owner: &crate::address::Owner,
    nodes: &mut [Node],
    styled: &[Styled],
    media: Option<String>,
) -> Vec<Command> {
    if styled.is_empty() {
        return Vec::new();
    }
    let inv = crate::classes::inventory(site);
    let mut taken: HashSet<String> = inv.iter().map(|c| c.name.clone()).collect();
    // Classes portées dans le nouveau contenu (une classe copiée sur deux parties n'est pas
    // propre).
    let mut count: HashMap<String, usize> = HashMap::new();
    walk(nodes, &mut |n| {
        for c in crate::textstyles::node_classes(n) {
            *count.entry(c).or_default() += 1;
        }
    });
    let mut out = Vec::new();
    for (nid, decls, ts) in styled {
        let mut found: Option<(String, Vec<Attr>)> = None;
        walk(nodes, &mut |n| {
            if let Node::Element {
                id: Some(i),
                tag,
                attrs,
                ..
            } = n
                && i == nid
            {
                found = Some((tag.clone(), attrs.clone()));
            }
        });
        let Some((tag, mut attrs)) = found else {
            continue;
        };
        // Classe écrite avec une expression : laissée telle quelle.
        if attrs.iter().any(|a| a.name == "class" && !plain_attr(a)) {
            continue;
        }
        let mut classes: Vec<String> = attrs
            .iter()
            .find(|a| a.name == "class")
            .and_then(|a| a.value.clone())
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if let Some(ts) = ts {
            classes.retain(|c| !crate::textstyles::is_style(site, c));
            if !ts.is_empty() && crate::textstyles::is_style(site, ts) {
                classes.push(ts.clone());
            }
        }
        // Seulement des réglages retirés, sans classe propre : rien à écrire.
        let sets = decls.iter().any(|(_, v)| v.is_some());
        if !decls.is_empty() {
            // Classe propre : hors style de texte, portée par cette partie seule (ailleurs dans
            // le site comme dans le texte). Une copie de la partie (texte coupé en deux) porte la même classe : l'élément
            // d'origine la garde, la copie en reçoit une à elle.
            let own = classes
                .iter()
                .find(|c| {
                    let info = inv.iter().find(|i| &i.name == *c);
                    let original = info.is_some_and(|i| {
                        i.uses
                            .iter()
                            .any(|u| u.at.node == *nid && u.at.owner == *owner)
                    });
                    !crate::textstyles::is_style(site, c)
                        && (count.get(*c).copied().unwrap_or(0) <= 1 || original)
                        && info.is_none_or(|i| {
                            i.uses
                                .iter()
                                .all(|u| u.at.node == *nid && u.at.owner == *owner)
                        })
                })
                .cloned();
            let own = match own {
                Some(c) => c,
                None if !sets => String::new(),
                None => {
                    let c = free_class(part_base(&tag), &mut taken);
                    classes.push(c.clone());
                    c
                }
            };
            if !own.is_empty() {
                let sel = format!(".{own}");
                let rule = crate::style::find_rule(site, &sel, &media);
                if let Some(cmd) =
                    crate::style::style_command(rule, sel, media.clone(), decls.clone())
                {
                    out.push(cmd);
                }
            }
        }
        let value = classes.join(" ");
        set_attr(
            &mut attrs,
            "class",
            (!value.is_empty()).then_some(value.as_str()),
        );
        set_node_attrs(nodes, nid, attrs);
    }
    out
}

/// Attributs de l'élément `id` remplacés.
fn set_node_attrs(nodes: &mut [Node], id: &str, new: Vec<Attr>) {
    for n in nodes.iter_mut() {
        if let Node::Element {
            id: Some(i),
            attrs,
            children,
            ..
        } = n
        {
            if i == id {
                *attrs = new;
                return;
            }
            set_node_attrs(children, id, new.clone());
        }
    }
}

/// Règles des classes propres aux parties retirées du texte (« Effacer la mise en forme ») :
/// classe portée par cette seule partie, plus nulle part ailleurs, règles faites d'elle seule.
fn orphan_rules(
    site: &Site,
    owner: &crate::address::Owner,
    dropped: &[String],
    kids: &[Node],
) -> Vec<Command> {
    if dropped.is_empty() {
        return Vec::new();
    }
    let mut kept: HashSet<String> = HashSet::new();
    walk(kids, &mut |n| {
        kept.extend(crate::textstyles::node_classes(n));
    });
    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for info in crate::classes::inventory(site) {
        if kept.contains(&info.name) || crate::textstyles::is_style(site, &info.name) {
            continue;
        }
        if info.uses.is_empty()
            || !info
                .uses
                .iter()
                .all(|u| u.at.owner == *owner && dropped.contains(&u.at.node))
        {
            continue;
        }
        for r in site.style_rules() {
            let Some(rid) = &r.id else { continue };
            if !info.rules.contains(rid) || seen.contains(rid) {
                continue;
            }
            let s = r.selector.trim();
            let only = s
                .strip_prefix('.')
                .and_then(|x| x.strip_prefix(info.name.as_str()))
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'));
            if only {
                seen.insert(rid.clone());
                out.push(Command::RemoveRule { rule: rid.clone() });
            }
        }
    }
    out
}
