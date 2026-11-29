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

/// Élément du site qui porte des classes.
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
    let mut out = Vec::new();
    for (kind, id, body) in site.owners() {
        let owner = owner_of(&kind, id);
        revel_model::ids::walk(body, &mut |n| {
            // Utilisation de composant : ses classes vont sur la racine du composant (laissées).
            if matches!(n, Node::Use { .. }) {
                return;
            }
            let Some(node) = revel_model::ids::node_id(n) else {
                return;
            };
            let Some((raw, tag)) = node_classes(n) else {
                return;
            };
            let (base, dynamic) = match crate::style::cond_classes(&raw) {
                Some((b, conds)) if raw.contains("{%") => (
                    b,
                    conds
                        .into_iter()
                        .flat_map(|(_, c)| {
                            c.split_whitespace().map(str::to_string).collect::<Vec<_>>()
                        })
                        .collect(),
                ),
                _ if raw.contains("{{") || raw.contains("{%") => return,
                _ => (raw.clone(), Vec::new()),
            };
            let classes: Vec<String> = base
                .split_whitespace()
                .filter(|c| valid_name(c))
                .map(str::to_string)
                .collect();
            if classes.is_empty() {
                return;
            }
            out.push(El {
                at: Target {
                    owner: owner.clone(),
                    node: node.to_string(),
                },
                text: TEXT_TAGS.contains(&tag.to_ascii_lowercase().as_str()),
                tag,
                classes,
                dynamic,
                name: revel_model::layer_name(n).map(str::to_string),
            });
        });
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
    let classes: Vec<String> = head[1..].split('.').map(str::to_string).collect();
    classes
        .iter()
        .all(|c| valid_name(c))
        .then(|| (classes, state.to_string()))
}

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

/// Partie simple d'une règle (classes puis état).
struct Simple {
    index: usize,
    rule: String,
    part: String,
    classes: Vec<String>,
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

fn analyse(site: &Site) -> Analysis {
    let els = elements(site);
    let statics: BTreeSet<String> = els.iter().flat_map(|e| e.classes.iter().cloned()).collect();
    let dynamics: BTreeSet<String> = els.iter().flat_map(|e| e.dynamic.iter().cloned()).collect();
    let styles: BTreeSet<String> = site
        .settings
        .text_styles
        .iter()
        .map(|t| t.class.clone())
        .collect();
    // Classes lues ailleurs que dans la feuille (cibles d'interactions, scripts : `.carte`).
    let mut anchors: BTreeSet<String> = BTreeSet::new();
    let trees =
        serde_json::to_string(&(&site.pages, &site.layouts, &site.components)).unwrap_or_default();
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
                    match simple(&p) {
                        Some((cs, state))
                            if cs
                                .iter()
                                .all(|c| statics.contains(c) && !dynamics.contains(c)) =>
                        {
                            let spec = specificity(&p);
                            simples.push(Simple {
                                index: i,
                                rule: id.clone(),
                                part: p.clone(),
                                classes: cs,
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
    let shared = |cs: &[String]| {
        cs.iter()
            .any(|c| users.get(c.as_str()).copied().unwrap_or(0) > 1)
    };
    // Copies de chaque élément qui suit au moins une règle partagée, dans l'ordre de la cascade
    // (ses règles propres comprises : leur place dans la cascade est gardée).
    let mut copies = Vec::new();
    let mut matched: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
    for (ei, e) in els.iter().enumerate() {
        let mine: Vec<&_> = simples
            .iter()
            .filter(|s| s.classes.iter().all(|c| e.classes.contains(c)))
            .collect();
        if !mine.iter().any(|s| shared(&s.classes)) {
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
    // Partie qui touche aussi un élément laissé : gardée (recopiée quand même sur les autres).
    let left = others(site);
    let removed: BTreeSet<(String, String)> = matched
        .keys()
        .filter(|(id, p)| {
            let cs = simples
                .iter()
                .find(|s| s.rule == *id && s.part == *p)
                .map(|s| s.classes.clone())
                .unwrap_or_default();
            !left.iter().any(|o| cs.iter().all(|c| o.contains(c)))
        })
        .cloned()
        .collect();
    let rules_copied = removed
        .iter()
        .filter(|(id, p)| {
            simples
                .iter()
                .find(|s| s.rule == *id && s.part == *p)
                .is_some_and(|s| shared(&s.classes))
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

fn text_groups(a: &Analysis) -> Groups {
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
    groups.retain(|g| g.1.len() >= 2);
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
        // Classe commune à tous ses éléments : son nom (`card__title` → « Card title »).
        let first = &a.els[groups[i].1[0]].classes;
        let common = first
            .iter()
            .find(|c| groups[i].1.iter().all(|e| a.els[*e].classes.contains(c)))
            .cloned();
        let base = if let Some(c) = common.filter(|_| heading.is_none()) {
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
    let a = analyse(site);
    let groups = text_groups(&a);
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
    let a = analyse(site);
    if a.copies.is_empty() {
        return Vec::new();
    }
    let groups = text_groups(&a);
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
        let name = names
            .get(gi)
            .cloned()
            .flatten()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| g.2.clone());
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
        let base = e
            .name
            .clone()
            .unwrap_or_else(|| e.classes.first().cloned().unwrap_or_else(|| e.tag.clone()));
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
            .filter(|c| a.anchors.contains(*c) || crate::textstyles::is_style(site, c))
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
            cmds.push(Command::InsertStyle {
                index,
                item: StyleItem::Rule(StyleRule {
                    id: Some(id),
                    selector: sel,
                    media: m.clone(),
                    decls: decls.clone(),
                }),
            });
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
    cmds
}

#[cfg(test)]
mod tests {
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
        assert!(
            plan.kept
                .iter()
                .any(|k| k.selector == ".tab.is-active" && k.why == Kept::State)
        );
        let cmds = to_layers(&s, &[Some("Card title".into())]);
        run(&mut s, cmds);
        // Classes gardées : `.card` (lue par la règle du survol d'un parent), `.tab` (état).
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
        let a = analyse(&s);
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
}
