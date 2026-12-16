//! Passage d'un site à classes aux styles par calque, et retour (D-207).
//!
//! **Vers les calques** : chaque élément reçoit une classe qui n'est qu'à lui, portant les valeurs
//! des règles de ses classes partagées (copiées dans l'ordre de la cascade : précision puis place
//! dans la feuille, de sorte que la valeur gagnante reste la même à chaque largeur et dans chaque
//! état). Les réglages de texte partagés par plusieurs éléments (mêmes valeurs à chaque largeur)
//! deviennent des styles de texte. Les règles qu'un calque ne peut pas porter (survol d'un parent,
//! voisins, classes posées par les scripts) restent dans la feuille du site, avec les classes
//! qu'elles lisent. Une vérification rejoue la cascade avant et après pour chaque élément à
//! chaque largeur du site.
//!
//! **Vers les classes** : les calques dont les réglages propres sont égaux (ou proches, au choix)
//! partagent une classe ; les écarts ramenés à la valeur la plus courante sont listés.

use crate::Command;
use crate::address::{Owner, Target};
use crate::classes::{node_classes, valid_name};
use crate::textstyles::specificity;
use revel_model::{Decl, Node, Site, StyleItem, StyleRule, TextStyle};
use std::collections::{BTreeMap, BTreeSet};

/// Englobant : balise et classes (`None` : classes dont la liste dépend d'un champ).
type Up = Option<(String, Vec<String>)>;

/// Place d'un arbre au rendu : englobants au-dessus de lui, du plus proche au plus lointain ;
/// `open` : la suite au-dessus est inconnue (composant sans utilisation connue, boucle).
#[derive(Debug, Clone, PartialEq)]
struct Ctx {
    chain: Vec<Up>,
    open: bool,
}

/// Nature d'un élément pour la lecture des règles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Classes écrites telles quelles : converti s'il le faut.
    Known,
    /// Classes écrites avec un champ : jamais converti ; une règle à balise qui pourrait le
    /// viser reste.
    Unknown,
    /// Contenu écrit en balisage ou produit au rendu (`{{ content | safe }}`, HTML brut) : ses
    /// éléments ne sont pas dans l'arbre ; une règle à balise qui pourrait les viser reste.
    Opaque,
}

/// Élément du site.
#[derive(Debug, Clone)]
struct El {
    at: Target,
    tag: String,
    /// Classes écrites telles quelles (hors classes posées selon un champ).
    classes: Vec<String>,
    /// Classes posées selon un champ (`{% if %}`) : traitées comme des classes d'état.
    dynamic: Vec<String>,
    /// Nom du calque, s'il en a un.
    name: Option<String>,
    text: bool,
    /// Englobants à chaque place où l'élément est rendu (composant utilisé à plusieurs endroits,
    /// page dans son gabarit).
    places: Vec<Ctx>,
    kind: Kind,
}

fn owner_of(kind: &revel_model::ids::OwnerKind, id: &str) -> Owner {
    match kind {
        revel_model::ids::OwnerKind::Page => Owner::Page(id.to_string()),
        revel_model::ids::OwnerKind::Layout => Owner::Layout(id.to_string()),
        revel_model::ids::OwnerKind::Component => Owner::Component(id.to_string()),
    }
}

const TEXT_TAGS: &[&str] = &[
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "p",
    "span",
    "a",
    "li",
    "label",
    "blockquote",
    "figcaption",
    "small",
    "strong",
    "em",
    "dt",
    "dd",
    "cite",
    "q",
    "time",
];

/// Classes des éléments laissés tels quels (utilisations de composants, classes écrites avec un
/// champ) : les règles qui les touchent restent.
fn others(site: &Site) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for (_, _, body) in site.owners() {
        revel_model::ids::walk(body, &mut |n| {
            let Some((raw, _)) = node_classes(n) else {
                return;
            };
            if matches!(n, Node::Use { .. }) || raw.contains("{{") {
                out.push(
                    raw.split_whitespace()
                        .filter(|c| valid_name(c))
                        .map(str::to_string)
                        .collect(),
                );
            }
        });
    }
    out
}

fn elements(site: &Site) -> Vec<El> {
    /// Classes écrites d'un élément (liste, classes selon un champ) ; `None` : écrites avec un
    /// champ.
    fn read(n: &Node) -> Option<(Vec<String>, Vec<String>, String)> {
        let (raw, tag) = node_classes(n)?;
        let (base, dynamic) = match crate::style::cond_classes(&raw) {
            Some((b, conds)) if raw.contains("{%") => (
                b,
                conds
                    .into_iter()
                    .flat_map(|(_, c)| c.split_whitespace().map(str::to_string).collect::<Vec<_>>())
                    .collect(),
            ),
            _ if raw.contains("{{") || raw.contains("{%") => return None,
            _ => (raw.clone(), Vec::new()),
        };
        let classes = base
            .split_whitespace()
            .filter(|c| valid_name(c))
            .map(str::to_string)
            .collect();
        Some((classes, dynamic, tag))
    }
    /// Balise d'un élément (celle de la racine d'un composant pour une utilisation : inconnue).
    fn tag_of(n: &Node) -> Option<String> {
        match n {
            Node::Element { tag, .. } => Some(tag.to_ascii_lowercase()),
            Node::Image(_) => Some("img".into()),
            _ => None,
        }
    }
    /// Englobant que l'élément `n` forme pour ses enfants.
    fn up_of(n: &Node) -> Up {
        let tag = tag_of(n)?;
        match node_classes(n) {
            None => Some((tag, Vec::new())),
            Some(_) => match read(n) {
                Some((c, d, _)) if d.is_empty() => Some((tag, c)),
                _ => None,
            },
        }
    }
    /// Place du contenu de la page dans son gabarit (`Slot`, ou `{{ content | safe }}`).
    fn is_slot(n: &Node) -> bool {
        match n {
            Node::Slot => true,
            Node::Out { expr } => {
                let e = expr.replace(' ', "");
                e == "content" || e == "content|safe"
            }
            _ => false,
        }
    }
    /// Contenu dont les éléments ne sont pas dans l'arbre.
    fn opaque(n: &Node, parent: Option<&Up>) -> bool {
        if is_slot(n) {
            return false;
        }
        match n {
            Node::Html { html } => {
                html.contains('<') && !matches!(parent, Some(Some((t, _))) if t == "svg")
            }
            Node::Out { expr } => {
                let e = expr.replace(' ', "");
                e.contains("|safe") || e.contains("|markdown") || e.contains("|raw")
            }
            _ => false,
        }
    }
    /// Premier parcours : englobants de chaque `Slot` d'un arbre, et de chaque utilisation de
    /// composant (avec l'arbre où elle est).
    fn scan(
        nodes: &[Node],
        owner: usize,
        up: &mut Vec<Up>,
        slots: &mut Vec<Vec<Up>>,
        uses: &mut BTreeMap<String, Vec<(usize, Vec<Up>)>>,
    ) {
        for n in nodes {
            match n {
                _ if is_slot(n) => slots.push(up.iter().rev().cloned().collect()),
                // Emplacement d'un composant (D-118) : le contenu passé va dans cet élément.
                Node::Element { attrs, .. }
                    if attrs.iter().any(|a| a.name == revel_model::SLOT_ATTR) =>
                {
                    let mut chain = vec![up_of(n)];
                    chain.extend(up.iter().rev().cloned());
                    slots.push(chain);
                }
                Node::Use { component, .. } => uses
                    .entry(component.clone())
                    .or_default()
                    .push((owner, up.iter().rev().cloned().collect())),
                _ => {}
            }
            // Enfants d'une utilisation : placés dans le composant (lus au second parcours).
            if matches!(n, Node::Use { .. }) {
                continue;
            }
            let element = matches!(n, Node::Element { .. });
            if element {
                up.push(up_of(n));
            }
            for list in revel_model::ids::child_lists(n) {
                scan(list, owner, up, slots, uses);
            }
            if element {
                up.pop();
            }
        }
    }
    /// Au-delà de ce nombre de places, la suite est tenue pour inconnue.
    const MAX: usize = 32;
    let owners = site.owners();
    let index: BTreeMap<(u8, &str), usize> = owners
        .iter()
        .enumerate()
        .map(|(i, (k, id, _))| {
            let k = match k {
                revel_model::ids::OwnerKind::Page => 0,
                revel_model::ids::OwnerKind::Layout => 1,
                revel_model::ids::OwnerKind::Component => 2,
            };
            ((k, *id), i)
        })
        .collect();
    let mut slots: Vec<Vec<Vec<Up>>> = vec![Vec::new(); owners.len()];
    let mut uses: BTreeMap<String, Vec<(usize, Vec<Up>)>> = BTreeMap::new();
    for (i, (_, _, body)) in owners.iter().enumerate() {
        scan(body, i, &mut Vec::new(), &mut slots[i], &mut uses);
    }
    /// Arbres du site lus au premier parcours.
    struct Trees<'a> {
        site: &'a Site,
        owners: &'a [(revel_model::ids::OwnerKind, &'a str, &'a Vec<Node>)],
        index: &'a BTreeMap<(u8, &'a str), usize>,
        slots: &'a [Vec<Vec<Up>>],
        uses: &'a BTreeMap<String, Vec<(usize, Vec<Up>)>>,
    }
    // Places de chaque arbre, de proche en proche (composant dans un composant).
    fn places_of(
        i: usize,
        t: &Trees,
        seen: &mut Vec<usize>,
        memo: &mut BTreeMap<usize, Vec<Ctx>>,
    ) -> Vec<Ctx> {
        let Trees {
            site,
            owners,
            index,
            slots,
            uses,
        } = t;
        if let Some(v) = memo.get(&i) {
            return v.clone();
        }
        let unknown = vec![Ctx {
            chain: Vec::new(),
            open: true,
        }];
        if seen.contains(&i) {
            return unknown;
        }
        seen.push(i);
        let (kind, id, _) = &owners[i];
        let mut v: Vec<Ctx> = match kind {
            revel_model::ids::OwnerKind::Layout => vec![Ctx {
                chain: Vec::new(),
                open: false,
            }],
            revel_model::ids::OwnerKind::Page => {
                match site
                    .pages
                    .iter()
                    .find(|p| p.id == *id)
                    .and_then(|p| p.layout.clone())
                {
                    None => vec![Ctx {
                        chain: Vec::new(),
                        open: false,
                    }],
                    Some(l) => match index.get(&(1, l.as_str())) {
                        Some(&li) if !slots[li].is_empty() => {
                            let outer = places_of(li, t, seen, memo);
                            let mut v = Vec::new();
                            for sc in &slots[li] {
                                for o in &outer {
                                    let mut chain = sc.clone();
                                    chain.extend(o.chain.iter().cloned());
                                    v.push(Ctx {
                                        chain,
                                        open: o.open,
                                    });
                                }
                            }
                            v
                        }
                        _ => unknown.clone(),
                    },
                }
            }
            revel_model::ids::OwnerKind::Component => match uses.get(*id) {
                Some(list) if !list.is_empty() => {
                    let mut v = Vec::new();
                    for (o, chain) in list {
                        for ctx in places_of(*o, t, seen, memo) {
                            let mut c = chain.clone();
                            c.extend(ctx.chain.iter().cloned());
                            v.push(Ctx {
                                chain: c,
                                open: ctx.open,
                            });
                        }
                    }
                    v
                }
                _ => unknown.clone(),
            },
        };
        v.dedup();
        if v.len() > MAX {
            v = unknown;
        }
        seen.pop();
        memo.insert(i, v.clone());
        v
    }
    let mut memo: BTreeMap<usize, Vec<Ctx>> = BTreeMap::new();
    let mut out = Vec::new();
    #[allow(clippy::too_many_arguments)]
    fn walk(
        nodes: &[Node],
        owner: &Owner,
        bases: &[Ctx],
        comp_slots: &dyn Fn(&str) -> Option<Vec<Vec<Up>>>,
        entries: bool,
        up: &mut Vec<Up>,
        out: &mut Vec<El>,
    ) {
        let here = |up: &Vec<Up>| -> Vec<Ctx> {
            bases
                .iter()
                .map(|b| {
                    let mut chain: Vec<Up> = up.iter().rev().cloned().collect();
                    chain.extend(b.chain.iter().cloned());
                    Ctx {
                        chain,
                        open: b.open,
                    }
                })
                .collect()
        };
        for n in nodes {
            // Place du corps d'un contenu (gabarit d'une collection) : HTML écrit dans le
            // contenu, dont les éléments ne sont pas des calques (`.texte h3` doit rester).
            if opaque(n, up.last()) || (entries && is_slot(n)) {
                out.push(El {
                    at: Target {
                        owner: owner.clone(),
                        node: String::new(),
                    },
                    tag: "*".into(),
                    classes: Vec::new(),
                    dynamic: Vec::new(),
                    name: None,
                    text: false,
                    places: here(up),
                    kind: Kind::Opaque,
                });
                continue;
            }
            if let Node::Use {
                component,
                children,
                ..
            } = n
            {
                // Contenu passé au composant : rendu à la place de son `Slot`.
                if !children.is_empty() {
                    let inner: Vec<Ctx> = match comp_slots(component) {
                        Some(list) if !list.is_empty() => {
                            let at = here(up);
                            let mut v = Vec::new();
                            for sc in &list {
                                for b in &at {
                                    let mut chain = sc.clone();
                                    chain.extend(b.chain.iter().cloned());
                                    v.push(Ctx {
                                        chain,
                                        open: b.open,
                                    });
                                }
                            }
                            v
                        }
                        _ => vec![Ctx {
                            chain: Vec::new(),
                            open: true,
                        }],
                    };
                    walk(
                        children,
                        owner,
                        &inner,
                        comp_slots,
                        entries,
                        &mut Vec::new(),
                        out,
                    );
                }
                continue;
            }
            let mine = match n {
                Node::Element { .. } if node_classes(n).is_none() => {
                    tag_of(n).map(|t| (Vec::new(), Vec::new(), t))
                }
                Node::Image(img) if img.class.is_none() => {
                    Some((Vec::new(), Vec::new(), "img".into()))
                }
                _ => read(n),
            };
            if let Some(node) = revel_model::ids::node_id(n)
                && let Some(tag) = tag_of(n)
            {
                let (classes, dynamic, kind) = match &mine {
                    Some((c, d, _)) => (c.clone(), d.clone(), Kind::Known),
                    None => (Vec::new(), Vec::new(), Kind::Unknown),
                };
                out.push(El {
                    at: Target {
                        owner: owner.clone(),
                        node: node.to_string(),
                    },
                    text: TEXT_TAGS.contains(&tag.as_str()),
                    tag,
                    classes,
                    dynamic,
                    name: revel_model::layer_name(n).map(str::to_string),
                    places: here(up),
                    kind,
                });
            }
            let element = matches!(n, Node::Element { .. });
            if element {
                up.push(up_of(n));
            }
            for list in revel_model::ids::child_lists(n) {
                walk(list, owner, bases, comp_slots, entries, up, out);
            }
            if element {
                up.pop();
            }
        }
    }
    let comp_slots = |c: &str| index.get(&(2, c)).map(|i| slots[*i].clone());
    let trees = Trees {
        site,
        owners: &owners,
        index: &index,
        slots: &slots,
        uses: &uses,
    };
    for (i, (kind, id, body)) in owners.iter().enumerate() {
        let owner = owner_of(kind, id);
        let bases = places_of(i, &trees, &mut Vec::new(), &mut memo);
        let entries = matches!(kind, revel_model::ids::OwnerKind::Layout)
            && site
                .collections
                .iter()
                .any(|c| c.layout.as_deref() == Some(*id));
        walk(
            body,
            &owner,
            &bases,
            &comp_slots,
            entries,
            &mut Vec::new(),
            &mut out,
        );
    }
    out
}

/// Parties d'un sélecteur séparées par des virgules (hors parenthèses).
fn parts(sel: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    for c in sel.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                v.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        v.push(cur.trim().to_string());
    }
    v
}

/// Partie lisible d'après l'arbre : éléments englobants (classes, `>` pour un parent direct),
/// puis l'élément (classes, état final : `.a .b:hover`, `.a > .b::before`).
#[derive(Debug, Clone, PartialEq)]
struct Pattern {
    /// Du plus proche au plus lointain : (balise, classes, parent direct).
    up: Vec<(Option<String>, Vec<String>, bool)>,
    /// Balise du sujet (`.faq details`), sinon `None`.
    tag: Option<String>,
    classes: Vec<String>,
    state: String,
}

impl Pattern {
    fn all_classes(&self) -> Vec<String> {
        let mut v = self.classes.clone();
        for (_, c, _) in &self.up {
            v.extend(c.iter().cloned());
        }
        v
    }

    /// L'élément `e` est visé (englobants lus du plus proche au plus lointain).
    fn matches(&self, e: &El) -> bool {
        self.test(e) == Some(true)
    }

    /// `Some` : visé ou non ; `None` : peut-être (englobant hors de l'arbre connu, classes
    /// écrites avec un champ, contenu en balisage, ou visé à une place et pas à une autre).
    fn test(&self, e: &El) -> Option<bool> {
        if e.kind != Kind::Known {
            // Ses classes (ou ses éléments) sont inconnues : seule une règle à balise sans classe
            // propre peut le viser ; les autres sont lues par `others`.
            if !self.classes.is_empty() || self.tag.is_none() {
                return Some(false);
            }
            if e.kind == Kind::Unknown
                && let Some(t) = &self.tag
                && !e.tag.eq_ignore_ascii_case(t)
            {
                return Some(false);
            }
        } else {
            if !self.classes.iter().all(|c| e.classes.contains(c)) {
                return Some(false);
            }
            if let Some(t) = &self.tag
                && !e.tag.eq_ignore_ascii_case(t)
            {
                return Some(false);
            }
        }
        let mut res: Option<Option<bool>> = None;
        for ctx in &e.places {
            let r = self.up_test(ctx, e.kind == Kind::Opaque);
            res = Some(match res {
                None => r,
                Some(prev) if prev == r => r,
                Some(_) => None,
            });
            if res == Some(None) {
                return None;
            }
        }
        let r = res.unwrap_or(Some(false));
        if e.kind != Kind::Known && r == Some(true) {
            return None;
        }
        r
    }

    /// Englobants d'une place : visé, non, peut-être. Contenu en balisage : ses propres
    /// englobants (dans le balisage) sont inconnus, `>` y est lu comme un espace.
    fn up_test(&self, ctx: &Ctx, loose: bool) -> Option<bool> {
        let ancestors = &ctx.chain;
        let mut i = 0;
        let mut unsure = false;
        for (tag, cs, direct) in &self.up {
            let fits = |a: &Up| {
                a.as_ref().map(|(t, a)| {
                    cs.iter().all(|c| a.contains(c))
                        && tag.as_ref().is_none_or(|x| t.eq_ignore_ascii_case(x))
                })
            };
            if *direct && !loose {
                match ancestors.get(i).map(fits) {
                    Some(Some(true)) => i += 1,
                    Some(None) => {
                        unsure = true;
                        i += 1;
                    }
                    Some(Some(false)) => return Some(false),
                    None if ctx.open => return None,
                    None => return Some(false),
                }
            } else {
                let mut found = false;
                while i < ancestors.len() {
                    match fits(&ancestors[i]) {
                        Some(true) => {
                            found = true;
                            i += 1;
                            break;
                        }
                        None => unsure = true,
                        Some(false) => {}
                    }
                    i += 1;
                }
                if !found {
                    return if ctx.open || unsure {
                        None
                    } else {
                        Some(false)
                    };
                }
            }
        }
        if unsure { None } else { Some(true) }
    }
}

/// Partie faite de classes (balise permise), d'englobants (espace ou `>`) et d'un état final ;
/// une classe au moins.
fn pattern(part: &str) -> Option<Pattern> {
    let s = part.trim().replace('>', " > ");
    let toks: Vec<&str> = s.split_whitespace().collect();
    let (last, rest) = toks.split_last()?;
    let (tag, classes, state) = tagged(last)?;
    let mut up = Vec::new();
    let mut direct = false;
    for t in rest.iter().rev() {
        if *t == ">" {
            direct = true;
            continue;
        }
        let (tg, cs, st) = tagged(t)?;
        if !st.is_empty() {
            return None;
        }
        up.push((tg, cs, direct));
        direct = false;
    }
    let p = Pattern {
        up,
        tag,
        classes,
        state,
    };
    (!p.all_classes().is_empty()).then_some(p)
}

/// Partie simple avec une balise facultative (`details`, `p.note`, `.a:hover`) : (balise,
/// classes, état).
fn tagged(part: &str) -> Option<(Option<String>, Vec<String>, String)> {
    let s = part.trim();
    let cut = s.find(['.', ':']).unwrap_or(s.len());
    let (head, rest) = s.split_at(cut);
    if head.is_empty() {
        let (cs, st) = simple(rest)?;
        return Some((None, cs, st));
    }
    if !head.chars().all(|c| c.is_ascii_alphanumeric())
        || !head.starts_with(|c: char| c.is_ascii_alphabetic())
    {
        return None;
    }
    let tag = Some(head.to_ascii_lowercase());
    if rest.is_empty() {
        return Some((tag, Vec::new(), String::new()));
    }
    if rest.starts_with(':') {
        if rest.contains(['(', ' ', '>', '+', '~', '[', '#', '*', '&', '.']) {
            return None;
        }
        return Some((tag, Vec::new(), rest.to_string()));
    }
    let (cs, st) = simple(rest)?;
    Some((tag, cs, st))
}

/// Partie faite de classes puis d'un état (`.a.b:hover`, `.a::before`) : (classes, état).
fn simple(part: &str) -> Option<(Vec<String>, String)> {
    let s = part.trim();
    if !s.starts_with('.') || s.contains([' ', '>', '+', '~', '[', '#', '*', '&']) {
        return None;
    }
    let cut = s.find(':').unwrap_or(s.len());
    let (head, state) = s.split_at(cut);
    // États sans argument seulement (`:hover`, `::before`, `:focus-visible`).
    if state.contains('(') {
        return None;
    }
    let mut classes: Vec<String> = head[1..].split('.').map(str::to_string).collect();
    if !classes.iter().all(|c| valid_name(c)) {
        return None;
    }
    // Classe posée par le script d'un outil (filtre ou onglet actif, lien copié) : état du calque,
    // comme dans le panneau Styles (D-243). `.filtre.is-active` → classe `filtre`, état
    // `.is-active` ; une seule, sans autre état.
    let marks: Vec<usize> = (0..classes.len())
        .filter(|i| STATE_CLASSES.contains(&classes[*i].as_str()))
        .collect();
    if state.is_empty() && marks.len() == 1 && classes.len() > 1 {
        let st = format!(".{}", classes.remove(marks[0]));
        return Some((classes, st));
    }
    Some((classes, state.to_string()))
}

/// Classes posées par les scripts des outils que le panneau Styles règle comme un état du calque
/// (« Active », média prêt, lien copié : `apps/revel-ui/src/styles/mod.rs`, `STATES`).
pub const STATE_CLASSES: &[&str] = &["is-active", "is-ready", "is-copied"];

/// Classes citées par un sélecteur.
fn cited(sel: &str) -> Vec<String> {
    crate::classes::selector_classes(sel)
}

/// Pourquoi une règle reste dans la feuille.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kept {
    /// État ou classe d'un élément parent (`.carte:hover .titre`).
    Parent,
    /// Élément voisin (`a + a`, `~`).
    Neighbour,
    /// Classe posée par un script ou selon un champ (`.onglet.is-active`).
    State,
    /// Condition (`@supports`) ou autre forme.
    Condition,
}

/// Règle gardée dans la feuille du site.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeptRule {
    pub selector: String,
    pub why: Kept,
}

/// Style de texte proposé : nom, d'où viennent ses valeurs (classes, balises), éléments qui le
/// suivront.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TextGroup {
    pub name: String,
    pub sources: Vec<String>,
    pub layers: usize,
}

/// Bilan du passage aux calques.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct LayersPlan {
    /// Règles de classes recopiées sur les calques.
    pub rules: usize,
    /// Calques qui reçoivent leurs propres réglages.
    pub layers: usize,
    pub text_styles: Vec<TextGroup>,
    pub kept: Vec<KeptRule>,
    /// Éléments et largeurs comparés, écarts trouvés.
    pub checked: usize,
    pub widths: usize,
    pub differences: usize,
}

impl LayersPlan {
    /// Le site n'a rien à convertir.
    pub fn is_empty(&self) -> bool {
        self.rules == 0
    }
}

/// Copie d'une règle pour un élément : état, média, déclarations.
type Copy = (String, Option<String>, Vec<Decl>);

/// Suite des réglages de texte d'un élément : (média, propriétés).
type Seq = Vec<(Option<String>, Vec<(String, String)>)>;

/// Partie simple d'une règle (englobants, classes, état).
struct Simple {
    index: usize,
    rule: String,
    part: String,
    pattern: Pattern,
    state: String,
    media: Option<String>,
    decls: Vec<Decl>,
    spec: (u32, u32, u32),
}

/// Analyse commune.
struct Analysis {
    els: Vec<El>,
    /// Pour chaque élément converti : copies dans l'ordre de la cascade.
    copies: Vec<(usize, Vec<Copy>)>,
    /// Parties simples recopiées (règle, partie) et retirées de la feuille.
    removed: BTreeSet<(String, String)>,
    /// Classes à garder sur les éléments (lues par une règle gardée ou par un attribut).
    anchors: BTreeSet<String>,
    kept: Vec<KeptRule>,
    rules_copied: usize,
}

fn analyse(site: &Site, scope: Option<&BTreeSet<String>>) -> Analysis {
    let els = elements(site);
    let statics: BTreeSet<String> = els.iter().flat_map(|e| e.classes.iter().cloned()).collect();
    let dynamics: BTreeSet<String> = els.iter().flat_map(|e| e.dynamic.iter().cloned()).collect();
    let styles: BTreeSet<String> = site
        .settings
        .text_styles
        .iter()
        .map(|t| t.class.clone())
        .collect();
    // Classes lues ailleurs que dans la feuille (cibles d'interactions, scripts : `.carte`) : arbres,
    // code des pages et code du site (Paramètres › Code, D-243).
    let mut anchors: BTreeSet<String> = BTreeSet::new();
    let trees = serde_json::to_string(&(
        &site.pages,
        &site.layouts,
        &site.components,
        &site.settings.code,
    ))
    .unwrap_or_default();
    for c in &statics {
        let needle = format!(".{c}");
        let mut from = 0;
        while let Some(i) = trees[from..].find(&needle) {
            let end = from + i + needle.len();
            let next = trees[end..].chars().next();
            if !next.is_some_and(|ch| ch.is_alphanumeric() || ch == '-' || ch == '_') {
                anchors.insert(c.clone());
                break;
            }
            from = end;
        }
    }
    let mut kept = Vec::new();
    let mut simples: Vec<Simple> = Vec::new();
    let items = site
        .stylesheet
        .as_ref()
        .map(|s| s.items.clone())
        .unwrap_or_default();
    for (i, item) in items.iter().enumerate() {
        match item {
            StyleItem::Rule(r) => {
                let Some(id) = r.id.clone() else { continue };
                for p in parts(&r.selector) {
                    let cls = cited(&p);
                    if cls.is_empty() || cls.iter().any(|c| styles.contains(c)) {
                        continue;
                    }
                    match pattern(&p) {
                        Some(pat)
                            if pat
                                .all_classes()
                                .iter()
                                .all(|c| statics.contains(c) && !dynamics.contains(c)) =>
                        {
                            let spec = specificity(&p);
                            let state = pat.state.clone();
                            simples.push(Simple {
                                index: i,
                                rule: id.clone(),
                                part: p.clone(),
                                pattern: pat,
                                state,
                                media: r.media.clone(),
                                decls: r.decls.clone(),
                                spec,
                            });
                        }
                        // Classes d'aucun élément (règle inutilisée, ou classe posée sur la page
                        // entière par un script) : laissée sans être listée.
                        _ if !cls.iter().any(|c| statics.contains(c)) => {}
                        _ => {
                            let why = if cls
                                .iter()
                                .any(|c| !statics.contains(c) || dynamics.contains(c))
                                && !p.contains(' ')
                            {
                                Kept::State
                            } else if p.contains('+') || p.contains('~') {
                                Kept::Neighbour
                            } else if p.contains(' ') || p.contains('>') {
                                Kept::Parent
                            } else {
                                Kept::Condition
                            };
                            anchors.extend(cls.into_iter().filter(|c| statics.contains(c)));
                            kept.push(KeptRule {
                                selector: p.clone(),
                                why,
                            });
                        }
                    }
                }
            }
            StyleItem::Comment { .. } => {}
            StyleItem::Raw { css } => {
                // Bloc gardé tel quel (`@supports`, `@layer`…) : ses classes restent.
                if !css.trim_start().starts_with("@font-face")
                    && !css.trim_start().starts_with("@keyframes")
                {
                    let cls = cited(css);
                    let ours: Vec<String> =
                        cls.into_iter().filter(|c| statics.contains(c)).collect();
                    if !ours.is_empty() {
                        anchors.extend(ours);
                        let head = css.split('{').next().unwrap_or("").trim().to_string();
                        kept.push(KeptRule {
                            selector: head,
                            why: Kept::Condition,
                        });
                    }
                }
            }
        }
    }
    // Éléments qui portent chaque classe : une classe d'un seul élément est déjà « par calque ».
    let mut users: BTreeMap<&str, usize> = BTreeMap::new();
    for e in &els {
        for c in &e.classes {
            *users.entry(c.as_str()).or_default() += 1;
        }
    }
    let shared_classes = |cs: &[String]| {
        cs.iter()
            .any(|c| users.get(c.as_str()).copied().unwrap_or(0) > 1)
    };
    // Règle à balise (`.faq details`) : l'élément n'a pas de classe à lui, reportée dès qu'elle
    // vise un élément.
    let hits: BTreeMap<(String, String), usize> = simples
        .iter()
        .filter(|s| s.pattern.tag.is_some())
        .map(|s| {
            (
                (s.rule.clone(), s.part.clone()),
                els.iter().filter(|e| s.pattern.matches(e)).count(),
            )
        })
        .collect();
    let shared = |s: &Simple| {
        shared_classes(&s.pattern.all_classes())
            || hits
                .get(&(s.rule.clone(), s.part.clone()))
                .is_some_and(|n| *n > 0)
    };
    // Copies de chaque élément qui suit au moins une règle partagée, dans l'ordre de la cascade
    // (ses règles propres comprises : leur place dans la cascade est gardée).
    let mut copies = Vec::new();
    let mut matched: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
    for (ei, e) in els.iter().enumerate() {
        // Règle qui le vise peut-être (englobant hors de son arbre) : élément laissé tel quel.
        if e.kind != Kind::Known || simples.iter().any(|s| s.pattern.test(e).is_none()) {
            continue;
        }
        let mine: Vec<&_> = simples.iter().filter(|s| s.pattern.matches(e)).collect();
        // Portée donnée (bloc posé) : ses éléments seuls, toute règle comprise.
        let wanted = match scope {
            Some(sc) => sc.contains(&e.at.node) && !mine.is_empty(),
            None => mine.iter().any(|s| shared(s)),
        };
        if !wanted {
            continue;
        }
        for s in &mine {
            matched
                .entry((s.rule.clone(), s.part.clone()))
                .or_insert((0, 0))
                .0 += 1;
        }
        let mut sorted = mine.clone();
        sorted.sort_by_key(|x| (x.spec, x.index));
        let list: Vec<Copy> = sorted
            .iter()
            .map(|s| (s.state.clone(), s.media.clone(), s.decls.clone()))
            .collect();
        copies.push((ei, list));
    }
    // Partie qui touche aussi un élément laissé (non converti, ou hors de la portée) : gardée
    // (recopiée quand même sur les autres).
    let left = others(site);
    let converted: BTreeSet<usize> = copies.iter().map(|(e, _)| *e).collect();
    let removed: BTreeSet<(String, String)> = matched
        .keys()
        .filter(|(id, p)| {
            let Some(sp) = simples.iter().find(|s| s.rule == *id && s.part == *p) else {
                return false;
            };
            // Classes d'un élément laissé : la règle peut le viser (à balise : par un englobant).
            let subject = if sp.pattern.classes.is_empty() {
                sp.pattern
                    .up
                    .first()
                    .map(|u| u.1.clone())
                    .unwrap_or_default()
            } else {
                sp.pattern.classes.clone()
            };
            !left.iter().any(|o| subject.iter().all(|c| o.contains(c)))
                && !els
                    .iter()
                    .enumerate()
                    .any(|(i, e)| !converted.contains(&i) && sp.pattern.test(e) != Some(false))
        })
        .cloned()
        .collect();
    // Règle gardée qui lit un englobant (`.a .b`) : ses classes d'englobants restent sur les
    // éléments, sinon elle ne viserait plus ce qu'elle vise encore.
    for sp in &simples {
        if !removed.contains(&(sp.rule.clone(), sp.part.clone())) {
            for (_, cs, _) in &sp.pattern.up {
                anchors.extend(cs.iter().cloned());
            }
        }
    }
    let rules_copied = removed
        .iter()
        .filter(|(id, p)| {
            simples
                .iter()
                .find(|s| s.rule == *id && s.part == *p)
                .is_some_and(shared)
        })
        .count();
    Analysis {
        els,
        copies,
        removed,
        anchors,
        kept,
        rules_copied,
    }
}

/// Copies voisines de même état et même média réunies ; une valeur écrasée plus loin dans la même
/// copie retirée.
fn merge(list: &[Copy]) -> Vec<Copy> {
    let mut out: Vec<Copy> = Vec::new();
    for (st, m, decls) in list {
        match out.last_mut() {
            Some((s2, m2, d2)) if s2 == st && m2 == m => {
                for d in decls {
                    d2.retain(|x| {
                        !(x.prop == d.prop && x.important == d.important)
                            || (x.important && !d.important)
                    });
                    if !(d2.iter().any(|x| x.prop == d.prop && x.important) && !d.important) {
                        d2.push(d.clone());
                    }
                }
            }
            _ => out.push((st.clone(), m.clone(), decls.clone())),
        }
    }
    out.retain(|c| !c.2.is_empty());
    out
}

/// Propriétés de texte d'un style (sans la couleur, qui reste au calque).
fn text_prop(p: &str) -> bool {
    crate::textstyles::PROPS.contains(&p) && p != "color"
}

/// Suite des réglages de texte d'un élément (état normal) : sa signature de style.
fn text_seq(list: &[Copy]) -> Seq {
    list.iter()
        .filter(|(st, _, _)| st.is_empty())
        .map(|(_, m, d)| {
            (
                m.clone(),
                d.iter()
                    .filter(|x| text_prop(&x.prop) && !x.important)
                    .map(|x| (x.prop.clone(), x.value.clone()))
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, d)| !d.is_empty())
        .collect()
}

/// Taille de base d'une suite de réglages de texte (pour nommer les styles).
fn base_size(seq: &Seq) -> f64 {
    seq.iter()
        .filter(|(m, _)| m.is_none())
        .flat_map(|(_, d)| d.iter())
        .filter(|(p, _)| p == "font-size")
        .filter_map(|(_, v)| {
            let v = v.trim();
            let n: String = v
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let x: f64 = n.parse().ok()?;
            Some(if v.ends_with("rem") || v.ends_with("em") {
                x * 16.0
            } else {
                x
            })
        })
        .next_back()
        .unwrap_or(16.0)
}

/// Groupes de styles de texte : (signature, éléments, nom proposé, sources).
/// Style de texte proposé : suite, éléments, nom, sources.
type Group = (Seq, Vec<usize>, String, Vec<String>);
type Groups = Vec<Group>;

/// `roles` : bloc posé, noms d'après le rôle seul (pas d'après ses classes) et taille du texte
/// courant du site.
fn text_groups(a: &Analysis, min: usize, roles: Option<f64>) -> Groups {
    let mut groups: Groups = Vec::new();
    for (ei, list) in &a.copies {
        let e = &a.els[*ei];
        if !e.text {
            continue;
        }
        let seq = text_seq(&merge(list));
        if !seq
            .iter()
            .any(|(_, d)| d.iter().any(|(p, _)| p == "font-size"))
        {
            continue;
        }
        match groups.iter_mut().find(|g| g.0 == seq) {
            Some(g) => g.1.push(*ei),
            None => groups.push((seq, vec![*ei], String::new(), Vec::new())),
        }
    }
    groups.retain(|g| g.1.len() >= min);
    // Noms : titres par niveau, textes par taille (le plus courant « Body »).
    let tag_of = |g: &Group| {
        let mut tags: Vec<String> =
            g.1.iter()
                .map(|i| a.els[*i].tag.to_ascii_lowercase())
                .collect();
        tags.sort();
        tags.dedup();
        tags
    };
    let mut used: Vec<String> = Vec::new();
    let mut name_of = |base: String| {
        let mut n = base.clone();
        let mut k = 2;
        while used.contains(&n) {
            n = format!("{base} {k}");
            k += 1;
        }
        used.push(n.clone());
        n
    };
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by(|x, y| base_size(&groups[*y].0).total_cmp(&base_size(&groups[*x].0)));
    let body = (0..groups.len())
        .filter(|i| {
            !tag_of(&groups[*i])
                .iter()
                .any(|t| t.starts_with('h') && t.len() == 2)
        })
        .max_by_key(|i| groups[*i].1.len());
    let body_size = body.map(|i| base_size(&groups[i].0)).unwrap_or(16.0);
    for i in order {
        let tags = tag_of(&groups[i]);
        let caps = groups[i]
            .0
            .iter()
            .flat_map(|(_, d)| d.iter())
            .any(|(p, v)| p == "text-transform" && v == "uppercase");
        let size = base_size(&groups[i].0);
        let heading = tags
            .iter()
            .find(|t| t.starts_with('h') && t.len() == 2 && t[1..].parse::<u8>().is_ok());
        // Classe commune à tous ses éléments : son nom (`card__title` → « Card title ») ; pas une
        // classe technique d'un autre outil (`framer-text`, `framer-styles-preset-…`), qui ne dit
        // rien du rôle du texte.
        let first = &a.els[groups[i].1[0]].classes;
        let common = first
            .iter()
            .filter(|c| telling_class(c))
            .find(|c| groups[i].1.iter().all(|e| a.els[*e].classes.contains(c)))
            .cloned();
        let quote = groups[i].1.iter().all(|e| {
            let el = &a.els[*e];
            matches!(el.tag.to_ascii_lowercase().as_str(), "blockquote" | "q")
                || el
                    .places
                    .iter()
                    .all(|p| p.chain.iter().flatten().any(|(t, _)| t == "blockquote"))
        });
        let base = if let Some(r) = roles {
            if let Some(h) = heading {
                format!("Heading {}", &h[1..])
            } else if caps {
                "Eyebrow".to_string()
            } else if quote {
                "Quote".to_string()
            } else if tags.iter().all(|t| t == "label") {
                "Label".to_string()
            } else if size > r + 1.0 {
                "Body large".to_string()
            } else if size < r - 1.0 {
                "Small".to_string()
            } else {
                "Body".to_string()
            }
        } else if let Some(c) = common.filter(|_| heading.is_none()) {
            let words = c.replace("__", " ").replace(['-', '_'], " ");
            let mut ch = words.trim().chars();
            ch.next()
                .map(|f| f.to_uppercase().collect::<String>() + ch.as_str())
                .unwrap_or_default()
        } else if let Some(h) = heading {
            format!("Heading {}", &h[1..])
        } else if caps {
            "Eyebrow".to_string()
        } else if Some(i) == body {
            "Body".to_string()
        } else if size > body_size {
            "Body large".to_string()
        } else {
            "Small".to_string()
        };
        groups[i].2 = name_of(base);
        // Sources : classes communes aux éléments, sinon leur balise.
        let first = &a.els[groups[i].1[0]].classes;
        let common: Vec<String> = first
            .iter()
            .filter(|c| groups[i].1.iter().all(|e| a.els[*e].classes.contains(c)))
            .map(|c| format!(".{c}"))
            .collect();
        groups[i].3 = if common.is_empty() { tags } else { common };
    }
    groups
}

/// Classe dont le nom dit quelque chose du texte (« card__title », « hero-lead ») : pas une classe
/// produite par un outil (Framer, Webflow), ni un nom fait de chiffres et de lettres au hasard.
fn telling_class(c: &str) -> bool {
    let l = c.to_ascii_lowercase();
    if ["framer-", "w-", "wf-", "rv-", "ts-", "css-", "sc-", "jsx-"]
        .iter()
        .any(|p| l.starts_with(p))
        || matches!(l.as_str(), "text" | "framer" | "paragraph" | "rich-text")
    {
        return false;
    }
    // Nom produit (« t7x9qz », « a1b2c3 ») : chiffres mêlés aux lettres dans un mot court.
    let digits = l.chars().filter(char::is_ascii_digit).count();
    !(digits >= 2 && l.len() <= 10 && !l.contains(['-', '_']))
}

/// Taille du texte courant du site : style « Body », sinon règle `body` / `html`, sinon 16 px.
fn site_body_size(site: &Site) -> f64 {
    if let Some(t) = site.settings.text_styles.iter().find(|t| t.name == "Body") {
        let seq = style_seq(site, &t.class);
        let b = base_size(&seq);
        if b > 0.0 {
            return b;
        }
    }
    for tag in ["body", "html"] {
        if let Some(px) = tag_font_size(site, tag) {
            return px;
        }
    }
    16.0
}

/// Taille de texte réglée par une règle de balise du site (`h2 { font-size }`, `h1, h2`), à
/// l'ordinateur, en pixels.
fn tag_font_size(site: &Site, tag: &str) -> Option<f64> {
    site.style_rules()
        .filter(|r| r.media.is_none() && parts(&r.selector).iter().any(|p| p.trim() == tag))
        .filter_map(|r| r.decls.iter().rev().find(|d| d.prop == "font-size"))
        .map(|d| {
            base_size(&vec![(
                None,
                vec![("font-size".to_string(), d.value.clone())],
            )])
        })
        .filter(|x| *x > 0.0)
        .last()
}

/// Largeurs du site pour la vérification : une par point de rupture (au milieu de sa plage).
fn widths(site: &Site) -> Vec<u32> {
    let mut v: Vec<u32> = vec![1440];
    for b in &site.breakpoints {
        if let Some(w) = b.max_width {
            v.push(w.saturating_sub(10).max(1));
        }
        if let Some(w) = b.min_width {
            v.push(w + 10);
        }
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// La requête média s'applique à la largeur `w` (les autres conditions, mode sombre compris, sont
/// comptées vraies : elles sont gardées telles quelles des deux côtés).
fn applies(media: &Option<String>, w: u32) -> bool {
    let Some(m) = media else { return true };
    let num = |key: &str| -> Option<f64> {
        let i = m.find(key)?;
        let rest = &m[i + key.len()..];
        let rest = rest.trim_start_matches([':', ' ']);
        let n: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        n.parse().ok()
    };
    let w = f64::from(w);
    num("max-width").is_none_or(|x| w <= x) && num("min-width").is_none_or(|x| w >= x)
}

/// Valeurs finales (état normal) d'une suite de copies à la largeur `w`.
fn resolve(list: &[Copy], w: u32) -> BTreeMap<String, String> {
    let mut normal: BTreeMap<String, String> = BTreeMap::new();
    let mut important: BTreeMap<String, String> = BTreeMap::new();
    for (st, m, decls) in list {
        if !st.is_empty() || !applies(m, w) {
            continue;
        }
        for d in decls {
            if d.important {
                important.insert(d.prop.clone(), d.value.clone());
            } else {
                normal.insert(d.prop.clone(), d.value.clone());
            }
        }
    }
    normal.extend(important);
    normal
}

/// Bilan du passage aux calques (rien n'est changé).
pub fn plan_layers(site: &Site) -> LayersPlan {
    let a = analyse(site, None);
    let groups = text_groups(&a, 2, None);
    let (checked, ws, differences) = check(site, &a, &groups);
    LayersPlan {
        rules: a.rules_copied,
        layers: a.copies.len(),
        text_styles: groups
            .iter()
            .map(|g| TextGroup {
                name: g.2.clone(),
                sources: g.3.clone(),
                layers: g.1.len(),
            })
            .collect(),
        kept: a.kept.clone(),
        checked,
        widths: ws,
        differences,
    }
}

/// Suites de copies après conversion : réglages propres (texte retiré s'il suit un style), style
/// de texte placé avant.
fn after(a: &Analysis, groups: &Groups, chosen: &[bool]) -> Vec<(usize, Vec<Copy>, Option<usize>)> {
    a.copies
        .iter()
        .map(|(ei, list)| {
            let merged = merge(list);
            let g = groups
                .iter()
                .enumerate()
                .position(|(gi, g)| chosen.get(gi).copied().unwrap_or(true) && g.1.contains(ei));
            let own: Vec<Copy> = match g {
                Some(_) => merged
                    .iter()
                    .map(|(st, m, d)| {
                        let keep: Vec<Decl> = if st.is_empty() {
                            d.iter()
                                .filter(|x| !text_prop(&x.prop) || x.important)
                                .cloned()
                                .collect()
                        } else {
                            d.clone()
                        };
                        (st.clone(), m.clone(), keep)
                    })
                    .filter(|c| !c.2.is_empty())
                    .collect(),
                None => merged,
            };
            (*ei, own, g)
        })
        .collect()
}

fn style_copies(g: &Group) -> Vec<Copy> {
    g.0.iter()
        .map(|(m, d)| {
            (
                String::new(),
                m.clone(),
                d.iter()
                    .map(|(p, v)| Decl {
                        prop: p.clone(),
                        value: v.clone(),
                        important: false,
                    })
                    .collect(),
            )
        })
        .collect()
}

/// Cascade rejouée avant et après pour chaque élément converti à chaque largeur : nombre
/// d'éléments, de largeurs, d'écarts.
fn check(site: &Site, a: &Analysis, groups: &Groups) -> (usize, usize, usize) {
    let ws = widths(site);
    let chosen = vec![true; groups.len()];
    let mut diff = 0;
    for ((_, before), (_, own, g)) in a.copies.iter().zip(after(a, groups, &chosen)) {
        let mut seq: Vec<Copy> = g.map(|g| style_copies(&groups[g])).unwrap_or_default();
        seq.extend(own);
        for w in &ws {
            if resolve(before, *w) != resolve(&seq, *w) {
                diff += 1;
            }
        }
    }
    (a.copies.len(), ws.len(), diff)
}

/// Classe libre d'après `base`.
fn free(base: &str, taken: &mut BTreeSet<String>) -> String {
    let base = match revel_model::slugify(base) {
        s if s.is_empty() || !valid_name(&s) => "layer".to_string(),
        s => s,
    };
    let mut n = 1;
    loop {
        let c = format!("{base}-{n}");
        if taken.insert(c.clone()) {
            return c;
        }
        n += 1;
    }
}

/// Commandes du passage aux calques ; `names` : nom de chaque style de texte proposé (`None` :
/// non créé, ses éléments gardent leurs réglages de texte).
pub fn to_layers(site: &Site, names: &[Option<String>]) -> Vec<Command> {
    convert_layers(site, names, None)
}

/// Passage aux calques des seuls éléments `scope` (identifiants) : bloc posé dans un site par
/// calque. Leurs textes suivent les styles du site de mêmes valeurs, sinon des styles créés.
pub fn to_layers_in(site: &Site, scope: &BTreeSet<String>) -> Vec<Command> {
    convert_layers(site, &[], Some(scope))
}

/// Suite des réglages de texte d'un style du site.
fn style_seq(site: &Site, class: &str) -> Seq {
    crate::textstyles::rules_of(site, class)
        .into_iter()
        .map(|r| {
            (
                r.media.clone(),
                r.decls
                    .iter()
                    .filter(|d| text_prop(&d.prop) && !d.important)
                    .map(|d| (d.prop.clone(), d.value.clone()))
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, d)| !d.is_empty())
        .collect()
}

fn convert_layers(
    site: &Site,
    names: &[Option<String>],
    scope: Option<&BTreeSet<String>>,
) -> Vec<Command> {
    let a = analyse(site, scope);
    if a.copies.is_empty() {
        return Vec::new();
    }
    let groups = text_groups(
        &a,
        if scope.is_some() { 1 } else { 2 },
        scope.map(|_| site_body_size(site)),
    );
    // Styles du site de mêmes valeurs : suivis plutôt que doublés.
    let existing: Vec<(Seq, String)> = site
        .settings
        .text_styles
        .iter()
        .map(|t| (style_seq(site, &t.class), t.class.clone()))
        .collect();
    let chosen: Vec<bool> = (0..groups.len())
        .map(|i| names.get(i).is_none_or(Option::is_some))
        .collect();
    let mut taken: BTreeSet<String> = crate::classes::inventory(site)
        .into_iter()
        .map(|c| c.name)
        .collect();
    let mut cmds: Vec<Command> = Vec::new();
    // Feuille : parties recopiées retirées (règle retirée quand il n'en reste rien).
    let items = site
        .stylesheet
        .as_ref()
        .map(|s| s.items.clone())
        .unwrap_or_default();
    for item in &items {
        let StyleItem::Rule(r) = item else { continue };
        let Some(id) = &r.id else { continue };
        let ps = parts(&r.selector);
        let rest: Vec<String> = ps
            .iter()
            .filter(|p| !a.removed.contains(&(id.clone(), (*p).clone())))
            .cloned()
            .collect();
        if rest.len() == ps.len() {
            continue;
        }
        cmds.push(if rest.is_empty() {
            Command::RemoveRule { rule: id.clone() }
        } else {
            Command::SetSelector {
                rule: id.clone(),
                selector: rest.join(", "),
            }
        });
    }
    // Styles de texte, puis réglages propres, à la fin de la feuille.
    let mut new_rules: Vec<StyleRule> = Vec::new();
    let mut ids = site.node_ids();
    let mut rule = |sel: String, media: Option<String>, decls: Vec<Decl>| {
        let id = revel_model::ids::fresh(&ids);
        ids.insert(id.clone());
        StyleRule {
            id: Some(id),
            selector: sel,
            media,
            decls,
        }
    };
    let mut styles = site.settings.text_styles.clone();
    let mut style_class: Vec<Option<String>> = vec![None; groups.len()];
    for (gi, g) in groups.iter().enumerate() {
        if !chosen[gi] {
            continue;
        }
        if let Some((_, c)) = existing.iter().find(|(seq, _)| *seq == g.0) {
            style_class[gi] = Some(c.clone());
            continue;
        }
        // Bloc posé : ses textes prennent ceux du site. Style du site de même rôle (« Heading 2 »,
        // « Body »), sinon, pour un titre, la règle de sa balise (`h2 { … }`) : les réglages de
        // texte du bloc sont laissés.
        if scope.is_some() {
            if let Some(t) = site.settings.text_styles.iter().find(|t| t.name == g.2) {
                style_class[gi] = Some(t.class.clone());
                continue;
            }
            let heading = g.2.strip_prefix("Heading ").map(|n| format!("h{n}"));
            if let Some(h) = heading
                && tag_font_size(site, &h).is_some()
            {
                continue;
            }
        }
        let name = names
            .get(gi)
            .cloned()
            .flatten()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| g.2.clone());
        // Nom déjà pris par un style du site : numéroté.
        let mut name = name.trim().to_string();
        let base_name = name.clone();
        let mut k = 2;
        while styles.iter().any(|t| t.name == name) {
            name = format!("{base_name} {k}");
            k += 1;
        }
        let class = free(&format!("ts-{name}"), &mut taken);
        styles.push(TextStyle {
            class: class.clone(),
            name: name.trim().to_string(),
        });
        for (st, m, d) in style_copies(g) {
            new_rules.push(rule(format!(".{class}{st}"), m, d));
        }
        style_class[gi] = Some(class);
    }
    if styles != site.settings.text_styles {
        cmds.push(Command::SetTextStyles { styles });
    }
    for (ei, own, g) in after(&a, &groups, &chosen) {
        let e = &a.els[ei];
        // Élément sans classe : d'après la classe de son plus proche englobant (`faq-details`).
        let near = || {
            e.places
                .first()
                .and_then(|p| {
                    p.chain.iter().flatten().find_map(|(_, c)| {
                        c.iter()
                            .find(|c| !crate::textstyles::is_style(site, c))
                            .cloned()
                    })
                })
                .map(|c| format!("{c}-{}", e.tag))
                .unwrap_or_else(|| e.tag.clone())
        };
        let base = e
            .name
            .clone()
            .unwrap_or_else(|| e.classes.first().cloned().unwrap_or_else(near));
        let own_class = (!own.is_empty()).then(|| free(&base, &mut taken));
        if let Some(c) = &own_class {
            for (st, m, d) in own {
                new_rules.push(rule(format!(".{c}{st}"), m, d));
            }
        }
        // Classes de l'élément : celles lues ailleurs, la sienne, celle de son style.
        let mut list: Vec<String> = e
            .classes
            .iter()
            .filter(|c| {
                a.anchors.contains(*c)
                    || crate::textstyles::is_style(site, c)
                    // État posé d'avance (filtre « Tous » actif) : gardé, le script le déplace.
                    || STATE_CLASSES.contains(&c.as_str())
            })
            .cloned()
            .collect();
        list.extend(own_class);
        if let Some(c) = g.and_then(|g| style_class[g].clone()) {
            list.push(c);
        }
        let Ok(node) = crate::address::node(site, &e.at) else {
            continue;
        };
        let raw = node_classes(node).map(|(v, _)| v).unwrap_or_default();
        // Classes posées selon un champ gardées telles quelles.
        let value = match crate::style::cond_classes(&raw) {
            Some((_, conds)) if raw.contains("{%") => {
                let mut v = list.join(" ");
                for (cond, cls) in conds {
                    v.push_str(&format!("{{% if {cond} %}} {cls}{{% endif %}}"));
                }
                v
            }
            _ => list.join(" "),
        };
        if let Some(c) = crate::textstyles::class_command(
            &e.at,
            node,
            (!value.trim().is_empty()).then_some(value),
        ) {
            cmds.push(c);
        }
    }
    // Éléments laissés (sans copie) : classes que seules des parties retirées lisaient
    // (`.carte` de `.carte h3`), retirées, pour que l'élément soit à lui seul.
    let mut cited_before: BTreeSet<String> = BTreeSet::new();
    let mut cited_after: BTreeSet<String> = BTreeSet::new();
    for item in &items {
        match item {
            StyleItem::Rule(r) => {
                for p in parts(&r.selector) {
                    let cs = cited(&p);
                    let gone =
                        r.id.as_ref()
                            .is_some_and(|id| a.removed.contains(&(id.clone(), p.clone())));
                    if gone {
                        cited_before.extend(cs);
                    } else {
                        cited_after.extend(cs);
                    }
                }
            }
            StyleItem::Raw { css } => cited_after.extend(cited(css)),
            StyleItem::Comment { .. } => {}
        }
    }
    let converted: BTreeSet<usize> = a.copies.iter().map(|(e, _)| *e).collect();
    for (ei, e) in a.els.iter().enumerate() {
        if e.kind != Kind::Known
            || converted.contains(&ei)
            || scope.is_some_and(|sc| !sc.contains(&e.at.node))
        {
            continue;
        }
        let keep: Vec<String> = e
            .classes
            .iter()
            .filter(|c| {
                // Bloc posé : ses classes que rien ne lit (repères sans réglage) retirées aussi.
                let read = cited_after.contains(*c)
                    || a.anchors.contains(*c)
                    || crate::textstyles::is_style(site, c)
                    || STATE_CLASSES.contains(&c.as_str());
                read || (scope.is_none() && !cited_before.contains(*c))
            })
            .cloned()
            .collect();
        if keep.len() == e.classes.len() {
            continue;
        }
        let Ok(node) = crate::address::node(site, &e.at) else {
            continue;
        };
        let raw = node_classes(node).map(|(v, _)| v).unwrap_or_default();
        let value = match crate::style::cond_classes(&raw) {
            Some((_, conds)) if raw.contains("{%") => {
                let mut v = keep.join(" ");
                for (cond, cls) in conds {
                    v.push_str(&format!("{{% if {cond} %}} {cls}{{% endif %}}"));
                }
                v
            }
            _ => keep.join(" "),
        };
        if let Some(c) = crate::textstyles::class_command(
            &e.at,
            node,
            (!value.trim().is_empty()).then_some(value),
        ) {
            cmds.push(c);
        }
    }
    // Règles ajoutées à la fin de la feuille, dans l'ordre.
    let mut index = items.len();
    // Les retraits ci-dessus réduisent la feuille avant les ajouts.
    index -= cmds
        .iter()
        .filter(|c| matches!(c, Command::RemoveRule { .. }))
        .count();
    for r in new_rules {
        cmds.push(Command::InsertStyle {
            index,
            item: StyleItem::Rule(r),
        });
        index += 1;
    }
    cmds
}

// ------------------------------------------------------------------------------------------------
// Vers les classes

/// Écart toléré entre deux valeurs pour les réunir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tolerance {
    Exact,
    /// ± 2 px, ± 3 %.
    Close,
    /// ± 4 px, ± 6 %.
    Loose,
}

impl Tolerance {
    fn px(self) -> f64 {
        match self {
            Tolerance::Exact => 0.0,
            Tolerance::Close => 2.0,
            Tolerance::Loose => 4.0,
        }
    }
    fn rel(self) -> f64 {
        match self {
            Tolerance::Exact => 0.0,
            Tolerance::Close => 0.03,
            Tolerance::Loose => 0.06,
        }
    }
}

/// Valeur ajustée dans un groupe : propriété, valeur du calque, valeur du groupe.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Adjusted {
    pub prop: String,
    pub from: String,
    pub to: String,
}

/// Groupe de calques réunis sous une classe.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClassGroup {
    /// Nom proposé pour la classe.
    pub class: String,
    /// Nom des calques (le premier).
    pub label: String,
    pub layers: usize,
    pub adjusted: Vec<Adjusted>,
    /// Calques dont une valeur est ajustée.
    pub adjusted_layers: usize,
}

/// Bilan du passage aux classes.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct ClassesPlan {
    pub groups: Vec<ClassGroup>,
    /// Calques qui gardent leurs réglages propres.
    pub alone: usize,
}

/// Calque à réglages propres : sa classe propre, ses règles (état, média, déclarations), la forme
/// de leurs sélecteurs (classe propre remplacée par `&`).
#[derive(Debug, Clone)]
struct Own {
    el: usize,
    class: String,
    rules: Vec<(String, String, Option<String>, Vec<Decl>)>,
}

fn owns(site: &Site, els: &[El]) -> Vec<Own> {
    let inv = crate::classes::inventory(site);
    let mut out = Vec::new();
    for (i, e) in els.iter().enumerate() {
        for c in &e.classes {
            if crate::textstyles::is_style(site, c) {
                continue;
            }
            let Some(info) = inv.iter().find(|x| x.name == *c) else {
                continue;
            };
            if info.uses.len() != 1 || info.rules.is_empty() {
                continue;
            }
            // Toutes ses règles sont simples et faites de classes de l'élément.
            let mut rules = Vec::new();
            let mut ok = true;
            for r in site
                .style_rules()
                .filter(|r| r.id.as_ref().is_some_and(|id| info.rules.contains(id)))
            {
                match simple(&r.selector) {
                    Some((cs, st)) if cs.iter().all(|x| e.classes.contains(x)) => {
                        let mut shape: Vec<String> = cs
                            .iter()
                            .map(|x| if x == c { "&".into() } else { x.clone() })
                            .collect();
                        shape.sort();
                        rules.push((shape.join("."), st, r.media.clone(), r.decls.clone()));
                    }
                    _ => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok && !rules.is_empty() {
                out.push(Own {
                    el: i,
                    class: c.clone(),
                    rules,
                });
                break;
            }
        }
    }
    out
}

/// Nombre et unité d'une valeur simple (`14px`, `1.5`, `50%`).
fn number(v: &str) -> Option<(f64, String)> {
    let v = v.trim();
    let n: String = v
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    if n.is_empty() {
        return None;
    }
    let unit = v[n.len()..].to_string();
    if unit.contains(' ') {
        return None;
    }
    Some((n.parse().ok()?, unit))
}

fn close(a: &str, b: &str, t: Tolerance) -> bool {
    if a == b {
        return true;
    }
    if t == Tolerance::Exact {
        return false;
    }
    match (number(a), number(b)) {
        (Some((x, u)), Some((y, v))) if u == v => {
            let d = (x - y).abs();
            if u == "px" || u.is_empty() && x.abs() > 2.0 {
                d <= t.px()
            } else {
                d <= t.rel() * x.abs().max(y.abs())
            }
        }
        _ => false,
    }
}

fn same_shape(a: &Own, b: &Own) -> bool {
    a.rules.len() == b.rules.len()
        && a.rules.iter().zip(&b.rules).all(|(x, y)| {
            x.0 == y.0
                && x.1 == y.1
                && x.2 == y.2
                && x.3.len() == y.3.len()
                && x.3
                    .iter()
                    .zip(&y.3)
                    .all(|(p, q)| p.prop == q.prop && p.important == q.important)
        })
}

fn fits(rep: &Own, o: &Own, t: Tolerance) -> bool {
    same_shape(rep, o)
        && rep.rules.iter().zip(&o.rules).all(|(x, y)| {
            x.3.iter()
                .zip(&y.3)
                .all(|(p, q)| close(&p.value, &q.value, t))
        })
}

type Clusters = Vec<Vec<usize>>;

fn cluster(own: &[Own], t: Tolerance) -> Clusters {
    let mut groups: Clusters = Vec::new();
    for (i, o) in own.iter().enumerate() {
        match groups.iter_mut().find(|g| fits(&own[g[0]], o, t)) {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups.retain(|g| g.len() >= 2);
    groups
}

/// Valeurs du groupe : pour chaque déclaration, la plus courante parmi ses calques.
fn representative(own: &[Own], g: &[usize]) -> Vec<(String, String, Option<String>, Vec<Decl>)> {
    let first = &own[g[0]];
    first
        .rules
        .iter()
        .enumerate()
        .map(|(ri, (shape, st, m, decls))| {
            let ds = decls
                .iter()
                .enumerate()
                .map(|(di, d)| {
                    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
                    for i in g {
                        *count
                            .entry(own[*i].rules[ri].3[di].value.as_str())
                            .or_default() += 1;
                    }
                    let best = count
                        .iter()
                        .max_by_key(|(v, n)| (**n, std::cmp::Reverse(v.len())))
                        .map(|(v, _)| v.to_string())
                        .unwrap_or_else(|| d.value.clone());
                    Decl {
                        prop: d.prop.clone(),
                        value: best,
                        important: d.important,
                    }
                })
                .collect();
            (shape.clone(), st.clone(), m.clone(), ds)
        })
        .collect()
}

/// Nom de groupe d'un calque : son nom, sinon sa classe propre sans numéro (`card__title-3` →
/// `card__title`), sinon sa balise.
fn class_base(e: &El, own: &str) -> String {
    let strip = |n: &str| {
        n.trim_end_matches(|c: char| c.is_ascii_digit())
            .trim_end_matches(['-', ' ', '_'])
            .to_string()
    };
    let n = e
        .name
        .as_deref()
        .map(strip)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| match strip(own) {
            x if x.is_empty() => e.tag.clone(),
            x => x,
        });
    match revel_model::slugify(&n.replace("__", "-")) {
        s if s.is_empty() || !valid_name(&s) => "group".into(),
        s => s,
    }
}

/// Nom lisible d'un groupe (`card-title` → « Card title »).
fn label_of(base: &str) -> String {
    let words = base.replace(['-', '_'], " ");
    let mut ch = words.trim().chars();
    ch.next()
        .map(|f| f.to_uppercase().collect::<String>() + ch.as_str())
        .unwrap_or_default()
}

/// Bilan du passage aux classes (rien n'est changé).
pub fn plan_classes(site: &Site, t: Tolerance) -> ClassesPlan {
    let els = elements(site);
    let own = owns(site, &els);
    let groups = cluster(&own, t);
    let mut taken: BTreeSet<String> = crate::classes::inventory(site)
        .into_iter()
        .map(|c| c.name)
        .collect();
    let grouped: usize = groups.iter().map(Vec::len).sum();
    ClassesPlan {
        alone: own.len() - grouped,
        groups: groups
            .iter()
            .map(|g| {
                let rep = representative(&own, g);
                let mut adjusted = Vec::new();
                let mut layers = 0;
                for i in g {
                    let mut any = false;
                    for (r, x) in own[*i].rules.iter().zip(&rep) {
                        for (d, y) in r.3.iter().zip(&x.3) {
                            if d.value != y.value {
                                any = true;
                                if !adjusted
                                    .iter()
                                    .any(|a: &Adjusted| a.prop == d.prop && a.from == d.value)
                                {
                                    adjusted.push(Adjusted {
                                        prop: d.prop.clone(),
                                        from: d.value.clone(),
                                        to: y.value.clone(),
                                    });
                                }
                            }
                        }
                    }
                    layers += usize::from(any);
                }
                let e = &els[own[g[0]].el];
                let base = class_base(e, &own[g[0]].class);
                let label = label_of(&base);
                let class = if taken.insert(base.clone()) {
                    base
                } else {
                    free(&base, &mut taken)
                };
                ClassGroup {
                    class,
                    label,
                    layers: g.len(),
                    adjusted,
                    adjusted_layers: layers,
                }
            })
            .collect(),
    }
}

/// Commandes du passage aux classes : `names[i]` nom de la classe du groupe `i` (`None` : groupe
/// laissé).
pub fn to_classes(site: &Site, t: Tolerance, names: &[Option<String>]) -> Vec<Command> {
    let els = elements(site);
    let own = owns(site, &els);
    let groups = cluster(&own, t);
    let mut taken: BTreeSet<String> = crate::classes::inventory(site)
        .into_iter()
        .map(|c| c.name)
        .collect();
    let mut cmds = Vec::new();
    let mut inserts: Vec<(usize, Command)> = Vec::new();
    let mut ids = site.node_ids();
    for (gi, g) in groups.iter().enumerate() {
        let fallback = || class_base(&els[own[g[0]].el], &own[g[0]].class);
        let name = match names.get(gi) {
            Some(Some(n)) => n.clone(),
            Some(None) => continue,
            None if names.is_empty() => fallback(),
            None => continue,
        };
        let slug = revel_model::slugify(&name);
        let class = if valid_name(&slug) && taken.insert(slug.clone()) {
            slug
        } else {
            free(&slug, &mut taken)
        };
        let rep = representative(&own, g);
        // Règles du groupe à la place de celles du premier calque (ordre de la cascade gardé).
        let first = &own[g[0]];
        let first_ids: Vec<String> = site
            .style_rules()
            .filter(|r| simple(&r.selector).is_some_and(|(cs, _)| cs.contains(&first.class)))
            .filter_map(|r| r.id.clone())
            .collect();
        for (k, (shape, st, m, decls)) in rep.iter().enumerate() {
            let sel: String = shape
                .split('.')
                .map(|x| {
                    if x == "&" {
                        format!(".{class}")
                    } else {
                        format!(".{x}")
                    }
                })
                .collect::<String>()
                + st;
            let Some(rid) = first_ids.get(k) else {
                continue;
            };
            let Ok(index) = crate::style::rule_index(site, rid) else {
                continue;
            };
            let id = revel_model::ids::fresh(&ids);
            ids.insert(id.clone());
            inserts.push((
                index,
                Command::InsertStyle {
                    index,
                    item: StyleItem::Rule(StyleRule {
                        id: Some(id),
                        selector: sel,
                        media: m.clone(),
                        decls: decls.clone(),
                    }),
                },
            ));
        }
        for i in g {
            let o = &own[*i];
            for r in site.style_rules() {
                if let Some(id) = &r.id
                    && simple(&r.selector).is_some_and(|(cs, _)| cs.contains(&o.class))
                {
                    cmds.push(Command::RemoveRule { rule: id.clone() });
                }
            }
            let e = &els[o.el];
            let Ok(node) = crate::address::node(site, &e.at) else {
                continue;
            };
            let raw = node_classes(node).map(|(v, _)| v).unwrap_or_default();
            let value: Vec<String> = raw
                .split_whitespace()
                .map(|w| {
                    if w == o.class {
                        class.clone()
                    } else {
                        w.to_string()
                    }
                })
                .collect();
            if let Some(c) = crate::textstyles::class_command(&e.at, node, Some(value.join(" "))) {
                cmds.push(c);
            }
        }
    }
    // Places lues sur la feuille d'origine : ajouts du dernier au premier (une insertion ne
    // décale pas les places d'avant ; à place égale, l'ordre d'écriture est gardé), puis retraits
    // et classes, qui visent des identifiants.
    let mut ordered: Vec<(usize, usize, Command)> = inserts
        .into_iter()
        .enumerate()
        .map(|(k, (i, c))| (i, k, c))
        .collect();
    ordered.sort_by_key(|o| std::cmp::Reverse((o.0, o.1)));
    let mut out: Vec<Command> = ordered.into_iter().map(|(_, _, c)| c).collect();
    out.extend(cmds);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn classes_qui_disent_le_role() {
        for c in ["card__title", "hero-lead", "eyebrow", "about-title"] {
            assert!(super::telling_class(c), "{c}");
        }
        for c in [
            "framer-text",
            "framer-styles-preset-jp479j",
            "w-richtext",
            "t7x9qz2",
            "text",
        ] {
            assert!(!super::telling_class(c), "{c}");
        }
    }

    use super::*;
    use revel_model::{Attr, Stylesheet};

    fn el(id: &str, tag: &str, class: &str) -> Node {
        Node::Element {
            id: Some(id.into()),
            tag: tag.into(),
            attrs: vec![Attr {
                name: "class".into(),
                value: Some(class.into()),
                when: None,
            }],
            children: vec![Node::Text { text: "x".into() }],
        }
    }

    fn rule(id: &str, sel: &str, media: Option<&str>, decls: &[(&str, &str)]) -> StyleItem {
        StyleItem::Rule(StyleRule {
            id: Some(id.into()),
            selector: sel.into(),
            media: media.map(str::to_string),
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

    const M: &str = "(max-width: 767px)";

    fn site() -> Site {
        let mut s = Site::new("a", "fr");
        let mut p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        p.body = vec![
            el("c1", "div", "card"),
            el("c2", "div", "card card--big"),
            el("t1", "h3", "card__title"),
            el("t2", "h3", "card__title"),
            el("l1", "p", "lead"),
            el("tab", "button", "tab"),
        ];
        s.pages.push(p);
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule("r0", "h3", None, &[("margin", "0")]),
                rule(
                    "r1",
                    ".card",
                    None,
                    &[("padding", "24px"), ("color", "red")],
                ),
                rule("r2", ".card.card--big", None, &[("padding", "40px")]),
                rule("r3", ".card--big", Some(M), &[("padding", "20px")]),
                rule(
                    "r4",
                    ".card__title",
                    None,
                    &[("font-size", "24px"), ("line-height", "1.2")],
                ),
                rule("r5", ".card__title", Some(M), &[("font-size", "20px")]),
                rule("r6", ".card:hover .card__title", None, &[("color", "blue")]),
                rule("r7", ".tab.is-active", None, &[("font-weight", "700")]),
                rule("r8", ".tab, .lead", None, &[("font-size", "18px")]),
                rule(
                    "r9",
                    ".card:hover",
                    None,
                    &[("transform", "translateY(-2px)")],
                ),
            ],
        });
        s
    }

    fn run(s: &mut Site, cmds: Vec<Command>) {
        crate::apply(s, &Command::Batch { commands: cmds }).unwrap();
    }

    fn classes(s: &Site, id: &str) -> Vec<String> {
        let at = Target {
            owner: Owner::Page("index".into()),
            node: id.into(),
        };
        crate::textstyles::node_classes(crate::address::node(s, &at).unwrap())
    }

    /// Classe posée par le script d'un outil (D-243) : `.filtre.is-active` devient l'état
    /// « Active » du calque de chaque bouton, le bouton actif d'avance garde `is-active` ; un lien de
    /// sommaire (classe posée seulement par le script) reçoit l'état sur son calque ; une classe
    /// lue par le code du site reste sur ses éléments.
    #[test]
    fn etat_actif_des_outils() {
        let mut s = Site::new("a", "fr");
        let mut p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        p.body = vec![
            el("f1", "button", "filtre is-active"),
            el("f2", "button", "filtre"),
            el("s1", "a", "lien"),
            el("s2", "a", "lien"),
            el("b1", "div", "bloc"),
            el("b2", "div", "bloc"),
        ];
        s.pages.push(p);
        // Classe lue par le code du site (Paramètres › Code) : gardée sur ses éléments.
        s.settings.code.head = "<style>.site .bloc{top:7rem}</style>".into();
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule("r1", ".filtre", None, &[("color", "gray")]),
                rule("r2", ".filtre.is-active", None, &[("color", "black")]),
                rule("r3", ".lien", None, &[("border-left-color", "gray")]),
                rule(
                    "r4",
                    ".lien.is-active",
                    None,
                    &[("border-left-color", "coral")],
                ),
                rule("r5", ".lien:hover", None, &[("color", "black")]),
                rule("r6", ".bloc", None, &[("color", "red")]),
            ],
        });
        let plan = plan_layers(&s);
        assert!(plan.kept.is_empty(), "{:?}", plan.kept);
        assert_eq!(plan.differences, 0);
        let cmds = to_layers(&s, &[]);
        run(&mut s, cmds);
        let (f1, f2, s1) = (classes(&s, "f1"), classes(&s, "f2"), classes(&s, "s1"));
        assert!(f1.contains(&"is-active".to_string()), "{f1:?}");
        assert!(!f2.contains(&"is-active".to_string()), "{f2:?}");
        // Plus aucune règle sur les classes partagées.
        for sel in [".filtre", ".filtre.is-active", ".lien", ".lien.is-active"] {
            assert!(!s.style_rules().any(|r| r.selector == sel), "{sel}");
        }
        // Chaque calque porte son état « Active » (et son survol).
        for c in [&f1, &f2, &s1] {
            let own = c.iter().find(|x| *x != "is-active").unwrap();
            let active = format!(".{own}.is-active");
            assert!(
                s.style_rules().any(|r| r.selector == active),
                "{active} : {:?}",
                s.style_rules().map(|r| &r.selector).collect::<Vec<_>>()
            );
        }
        let b1 = classes(&s, "b1");
        assert!(b1.contains(&"bloc".to_string()) && b1.len() == 2, "{b1:?}");
        let hover = format!(".{}:hover", s1[0]);
        assert!(s.style_rules().any(|r| r.selector == hover));
        // Second passage : rien à convertir.
        assert!(plan_layers(&s).is_empty());
    }

    /// Règles à balise lues à chaque place de rendu : page dans son gabarit, contenu passé à
    /// l'emplacement d'un composant ; contenu en balisage : règle gardée.
    #[test]
    fn places_de_rendu() {
        let mut s = Site::new("a", "fr");
        let json = serde_json::json!({
            "pages": [{"id": "index", "path": "/", "layout": "base", "body": [
                {"node": "element", "id": "sec", "tag": "section", "attrs": [{"name": "class", "value": "faq"}], "children": [
                    {"node": "element", "id": "d1", "tag": "details", "children": []},
                    {"node": "element", "id": "d2", "tag": "details", "children": []},
                    {"node": "use", "id": "u1", "component": "box", "children": [
                        {"node": "element", "id": "q1", "tag": "p", "children": []}
                    ]}
                ]},
                {"node": "element", "id": "art", "tag": "article", "attrs": [{"name": "class", "value": "prose"}], "children": [
                    {"node": "element", "id": "a1", "tag": "p", "children": []},
                    {"node": "out", "expr": "body | safe"}
                ]}
            ]}],
            "layouts": [{"id": "base", "body": [
                {"node": "element", "id": "m", "tag": "main", "attrs": [{"name": "class", "value": "site"}], "children": [{"node": "slot"}]}
            ]}],
            "components": [{"id": "box", "body": [
                {"node": "element", "id": "b0", "tag": "div", "attrs": [{"name": "class", "value": "box"}], "children": [
                    {"node": "element", "id": "b1", "tag": "div", "attrs": [{"name": "data-revel-slot"}], "children": []}
                ]}
            ]}]
        });
        s.pages = serde_json::from_value(json["pages"].clone()).unwrap();
        s.layouts = serde_json::from_value(json["layouts"].clone()).unwrap();
        s.components = serde_json::from_value(json["components"].clone()).unwrap();
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule("r1", ".site .faq details", None, &[("padding", "8px")]),
                rule("r2", ".faq .box p", None, &[("margin", "0")]),
                rule("r3", ".prose p", None, &[("margin", "0 0 1em")]),
            ],
        });
        let plan = plan_layers(&s);
        assert_eq!(plan.differences, 0, "{plan:?}");
        let cmds = to_layers(&s, &[]);
        run(&mut s, cmds);
        let sels: Vec<String> = s.style_rules().map(|r| r.selector.clone()).collect();
        // Gabarit (`.site`) et emplacement du composant (`.box`) lus : règles reportées.
        assert!(!sels.iter().any(|x| x == ".site .faq details"), "{sels:?}");
        assert!(!sels.iter().any(|x| x == ".faq .box p"), "{sels:?}");
        assert!(!classes(&s, "d1").is_empty() && classes(&s, "d1") != classes(&s, "d2"));
        assert!(!classes(&s, "q1").is_empty());
        // `.prose p` peut viser le contenu écrit en balisage : gardée, `.prose` aussi.
        assert!(sels.iter().any(|x| x == ".prose p"), "{sels:?}");
        assert!(classes(&s, "art").contains(&"prose".to_string()));
    }

    /// Corps d'un contenu de collection placé dans son gabarit : son HTML n'a pas de calques, la
    /// règle `.texte h3` reste (site matv, page d'un projet).
    #[test]
    fn corps_d_un_contenu_garde() {
        let mut s = Site::new("a", "fr");
        let json = serde_json::json!({
            "layouts": [{"id": "projet", "body": [
                {"node": "element", "id": "t", "tag": "div", "attrs": [{"name": "class", "value": "texte"}], "children": [
                    {"node": "element", "id": "h", "tag": "h3", "children": []},
                    {"node": "slot"}
                ]}
            ]}],
            "collections": [{"id": "projets", "folder": "content/projets", "path": "/p/{{ slug }}/", "layout": "projet"}]
        });
        s.layouts = serde_json::from_value(json["layouts"].clone()).unwrap();
        s.collections = serde_json::from_value(json["collections"].clone()).unwrap();
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule("r1", ".texte", None, &[("color", "gray")]),
                rule("r2", ".texte h3", None, &[("color", "black")]),
            ],
        });
        let cmds = to_layers(&s, &[]);
        run(&mut s, cmds);
        let sels: Vec<String> = s.style_rules().map(|r| r.selector.clone()).collect();
        assert!(sels.iter().any(|x| x == ".texte h3"), "{sels:?}");
    }

    #[test]
    fn vers_les_calques() {
        let mut s = site();
        let plan = plan_layers(&s);
        assert_eq!(plan.differences, 0, "{plan:?}");
        // `.lead` et `.tab` n'ont qu'un élément : déjà par calque, laissés.
        assert_eq!(plan.layers, 4);
        assert_eq!(plan.text_styles.len(), 1, "{:?}", plan.text_styles);
        assert_eq!(plan.text_styles[0].name, "Heading 3");
        assert_eq!(plan.text_styles[0].layers, 2);
        assert!(
            plan.kept
                .iter()
                .any(|k| k.selector == ".card:hover .card__title" && k.why == Kept::Parent)
        );
        // `.tab.is-active` : état « Active » du calque (D-243), plus une règle gardée.
        assert!(!plan.kept.iter().any(|k| k.selector == ".tab.is-active"));
        let cmds = to_layers(&s, &[Some("Card title".into())]);
        run(&mut s, cmds);
        // Classes gardées : `.card` (lue par la règle du survol d'un parent), `.tab` (seul élément
        // de sa classe : déjà par calque).
        let c2 = classes(&s, "c2");
        assert!(
            c2.contains(&"card".to_string()) && !c2.contains(&"card--big".to_string()),
            "{c2:?}"
        );
        assert_eq!(classes(&s, "tab"), vec!["tab".to_string()]);
        let t1 = classes(&s, "t1");
        assert!(
            t1.iter().any(|c| c.starts_with("ts-card-title"))
                && t1.contains(&"card__title".to_string()),
            "{t1:?}"
        );
        // Règles simples retirées, règles gardées là.
        assert!(!s.style_rules().any(|r| r.selector == ".card.card--big"));
        assert!(
            s.style_rules()
                .any(|r| r.selector == ".card:hover .card__title")
        );
        assert!(s.style_rules().any(|r| r.selector == ".tab.is-active"));
        assert!(s.style_rules().any(|r| r.selector == ".tab, .lead"));
        assert_eq!(s.settings.text_styles.len(), 1);
        // Second passage : rien à convertir (les classes propres le sont déjà).
        let again = plan_layers(&s);
        assert!(again.is_empty(), "{again:?}");
        assert!(to_layers(&s, &[]).is_empty());
    }

    #[test]
    fn cascade_et_largeurs() {
        let s = site();
        let a = analyse(&s, None);
        let (_, list) = a
            .copies
            .iter()
            .find(|(e, _)| a.els[*e].at.node == "c2")
            .unwrap();
        // `.card.card--big` (2 classes) l'emporte sur `.card--big` du mobile : 40px partout.
        assert_eq!(
            resolve(list, 1440).get("padding").map(String::as_str),
            Some("40px")
        );
        assert_eq!(
            resolve(list, 400).get("padding").map(String::as_str),
            Some("40px")
        );
        let merged = merge(list);
        assert_eq!(
            resolve(&merged, 400).get("padding").map(String::as_str),
            Some("40px")
        );
        assert!(applies(&Some(M.into()), 700) && !applies(&Some(M.into()), 800));
    }

    #[test]
    fn vers_les_classes() {
        let mut s = Site::new("a", "fr");
        let mut p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        p.body = vec![
            el("b1", "a", "button-1"),
            el("b2", "a", "button-2"),
            el("b3", "a", "button-3"),
            el("x", "div", "box-1"),
        ];
        s.pages.push(p);
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule(
                    "r1",
                    ".button-1",
                    None,
                    &[("padding", "14px"), ("color", "red")],
                ),
                rule("r1h", ".button-1:hover", None, &[("opacity", "0.8")]),
                rule(
                    "r2",
                    ".button-2",
                    None,
                    &[("padding", "16px"), ("color", "red")],
                ),
                rule("r2h", ".button-2:hover", None, &[("opacity", "0.8")]),
                rule(
                    "r3",
                    ".button-3",
                    None,
                    &[("padding", "16px"), ("color", "red")],
                ),
                rule("r3h", ".button-3:hover", None, &[("opacity", "0.8")]),
                rule("r4", ".box-1", None, &[("padding", "16px")]),
            ],
        });
        assert!(plan_classes(&s, Tolerance::Exact).groups[0].layers == 2);
        let plan = plan_classes(&s, Tolerance::Close);
        assert_eq!(plan.groups.len(), 1);
        let g = &plan.groups[0];
        assert_eq!((g.layers, g.adjusted_layers, plan.alone), (3, 1, 1));
        assert_eq!(g.adjusted[0].from, "14px");
        assert_eq!(g.adjusted[0].to, "16px");
        let cmds = to_classes(&s, Tolerance::Close, &[Some("button".into())]);
        run(&mut s, cmds);
        for id in ["b1", "b2", "b3"] {
            assert_eq!(classes(&s, id), vec!["button".to_string()]);
        }
        let sels: Vec<&str> = s.style_rules().map(|r| r.selector.as_str()).collect();
        assert_eq!(sels, vec![".button", ".button:hover", ".box-1"]);
    }

    /// Bloc posé dans un site par calque : aucune classe partagée, textes suivant les styles du
    /// site ; le second bloc reprend les styles créés par le premier.
    #[test]
    fn tous_les_blocs_par_calque() {
        use crate::make::Preset;
        let page = || -> revel_model::Page {
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap()
        };
        let put = |s: &mut Site, preset: Preset| {
            let cmd = Command::InsertPreset {
                parent: crate::address::Parent::root(Owner::Page("index".into())),
                index: 0,
                preset,
                text: String::new(),
                per_layer: true,
            };
            crate::apply(s, &cmd).unwrap();
        };
        for preset in Preset::ALL.into_iter().filter(|p| p.block().is_some()) {
            let mut s = Site::new("a", "fr");
            s.pages.push(page());
            s.stylesheet = Some(Stylesheet {
                url: "/s.css".into(),
                source: None,
                items: vec![],
            });
            put(&mut s, preset);
            put(&mut s, preset);
            let inv = crate::classes::inventory(&s);
            let shared: Vec<&str> = inv
                .iter()
                .filter(|c| !crate::textstyles::is_style(&s, &c.name) && c.uses.len() > 1)
                .map(|c| c.name.as_str())
                .collect();
            assert!(
                shared.is_empty(),
                "{preset:?} : classes partagées {shared:?}"
            );
            assert!(
                !s.settings.text_styles.is_empty(),
                "{preset:?} : styles de texte"
            );
            // Noms d'après le rôle, jamais d'après les classes du bloc.
            for t in &s.settings.text_styles {
                assert!(
                    t.name.starts_with("Heading ")
                        || ["Eyebrow", "Quote", "Label", "Body", "Body large", "Small"]
                            .contains(&t.name.as_str()),
                    "{preset:?} : {}",
                    t.name
                );
            }
        }
        // Site qui a déjà ses styles : « Heading 2 » repris tel quel ; règle `h3` : le titre
        // du bloc la suit (pas de style, pas de taille propre).
        let mut s = Site::new("a", "fr");
        s.pages.push(page());
        let rule = |id: &str, sel: &str, decls: &[(&str, &str)]| {
            StyleItem::Rule(StyleRule {
                id: Some(id.into()),
                selector: sel.into(),
                media: None,
                decls: decls
                    .iter()
                    .map(|(p, v)| Decl {
                        prop: (*p).into(),
                        value: (*v).into(),
                        important: false,
                    })
                    .collect(),
            })
        };
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule("r1", "h3", &[("font-size", "22px")]),
                rule(
                    "r2",
                    ".ts-h2",
                    &[("font-size", "30px"), ("line-height", "1.2")],
                ),
            ],
        });
        s.settings.text_styles.push(TextStyle {
            class: "ts-h2".into(),
            name: "Heading 2".into(),
        });
        put(&mut s, Preset::BlockFeatures);
        assert_eq!(
            s.settings.text_styles.len(),
            1,
            "{:?}",
            s.settings.text_styles
        );
        let html = serde_json::to_string(&s.pages[0].body).unwrap();
        assert!(html.contains("ts-h2"), "titre du bloc sur le style du site");
        let sheet: Vec<String> = s
            .style_rules()
            .filter(|r| r.id.as_deref() != Some("r1") && r.id.as_deref() != Some("r2"))
            .flat_map(|r| r.decls.iter().map(|d| d.prop.clone()))
            .collect();
        assert!(
            !sheet.iter().any(|p| p == "font-size"),
            "aucune taille de texte propre au bloc : {sheet:?}"
        );
    }

    #[test]
    fn bloc_par_calque() {
        let mut s = Site::new("a", "fr");
        let p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        s.pages.push(p);
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![],
        });
        let put = |s: &mut Site| {
            let cmd = Command::InsertPreset {
                parent: crate::address::Parent::root(Owner::Page("index".into())),
                index: 0,
                preset: crate::make::Preset::BlockHero,
                text: String::new(),
                per_layer: true,
            };
            crate::apply(s, &cmd).unwrap();
        };
        put(&mut s);
        let inv = crate::classes::inventory(&s);
        let shared: Vec<&str> = inv
            .iter()
            .filter(|c| c.uses.len() > 1 && !crate::textstyles::is_style(&s, &c.name))
            .map(|c| c.name.as_str())
            .collect();
        assert!(shared.is_empty(), "{shared:?}");
        let styles = s.settings.text_styles.len();
        assert!(styles > 0, "textes du bloc avec des styles");
        put(&mut s);
        assert_eq!(s.settings.text_styles.len(), styles, "styles repris");
        let inv = crate::classes::inventory(&s);
        let shared: Vec<(String, Vec<String>)> = inv
            .iter()
            .filter(|c| !crate::textstyles::is_style(&s, &c.name) && c.uses.len() > 1)
            .map(|c| {
                (
                    c.name.clone(),
                    s.style_rules()
                        .filter(|r| r.id.as_ref().is_some_and(|i| c.rules.contains(i)))
                        .map(|r| r.selector.clone())
                        .collect(),
                )
            })
            .collect();
        assert!(shared.is_empty(), "classes partagées : {shared:?}");
    }
}
