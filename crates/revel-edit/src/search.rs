//! Outil « Search » dans l'éditeur (D-237) : structure de l'élément selon la portée et l'allure,
//! réglages écrits en attributs (règle D-223), liste du CMS cherchée, boutons de filtres associés.
//! Les parties sont des calques ordinaires (champ, résultats, résultat…), réglables dans Styles.

use crate::EditError;
use crate::address::{self, Branch, Parent, Target};
use crate::command::Command;
use crate::listfilters;
use revel_model::ids::fresh;
use revel_model::search::{self as m, Look, Scope, Search, part};
use revel_model::{Attr, BASE_ATTR, Node, PART_ATTR, Site};
use std::collections::HashSet;

/// Textes de l'outil (langue de l'interface à l'insertion, traduits ensuite dans Localization).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texts {
    pub placeholder: String,
    pub empty: String,
    /// Bouton de l'allure « Window ».
    pub open: String,
    /// Exemples des modèles de résultats.
    pub group: String,
    pub title: String,
    pub excerpt: String,
    pub section: String,
    pub previous: String,
    pub next: String,
}

impl Texts {
    /// `Search…|No result|Search|Section|Page title|A few words around the match|Part of the page|Previous|Next`.
    pub fn parse(text: &str) -> Texts {
        let mut p = text.split('|').map(str::trim);
        let mut next = |d: &str| p.next().filter(|s| !s.is_empty()).unwrap_or(d).to_string();
        Texts {
            placeholder: next("Search…"),
            empty: next("No result"),
            open: next("Search"),
            group: next("Section"),
            title: next("Page title"),
            excerpt: next("A few words around the match"),
            section: next("Part of the page"),
            previous: next("Previous"),
            next: next("Next"),
        }
    }
}

const SEARCH_ICON: &str = "<circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-4-4\"/>";
const UP_ICON: &str = "<path d=\"m6 15 6-6 6 6\"/>";
const DOWN_ICON: &str = "<path d=\"m6 9 6 6 6-6\"/>";

struct Ids(HashSet<String>);
impl Ids {
    fn next(&mut self) -> Option<String> {
        let i = fresh(&self.0);
        self.0.insert(i.clone());
        Some(i)
    }
}

fn a(name: &str, value: &str) -> Attr {
    Attr {
        name: name.into(),
        value: Some(value.into()),
        when: None,
    }
}
fn el(id: Option<String>, tag: &str, attrs: Vec<Attr>, children: Vec<Node>) -> Node {
    Node::Element {
        id,
        tag: tag.into(),
        attrs,
        children,
    }
}
fn txt(t: &str) -> Node {
    Node::Text { text: t.into() }
}
fn icon(ids: &mut Ids, d: &str) -> Node {
    el(
        ids.next(),
        "svg",
        vec![
            a("viewBox", "0 0 24 24"),
            a("width", "24"),
            a("height", "24"),
            a("fill", "none"),
            a("stroke", "currentColor"),
            a("stroke-width", "2"),
            a("stroke-linecap", "round"),
            a("stroke-linejoin", "round"),
            a("aria-hidden", "true"),
        ],
        vec![Node::Html { html: d.into() }],
    )
}

/// Champ selon la portée : icône, saisie, raccourci (Site, Liste) ; compteur et précédent /
/// suivant (Page).
fn field(ids: &mut Ids, scope: Scope, t: &Texts) -> Node {
    let mut kids = vec![
        icon(ids, SEARCH_ICON),
        el(
            ids.next(),
            "input",
            vec![
                a(PART_ATTR, part::INPUT),
                a("type", "search"),
                a("placeholder", &t.placeholder),
                a("aria-label", &t.placeholder),
                a("autocomplete", "off"),
                a("spellcheck", "false"),
            ],
            vec![],
        ),
    ];
    if scope == Scope::Page {
        kids.push(el(
            ids.next(),
            "span",
            vec![a(PART_ATTR, part::COUNT), a("aria-live", "polite")],
            vec![],
        ));
        for (p, label, d) in [
            (part::PREV, &t.previous, UP_ICON),
            (part::NEXT, &t.next, DOWN_ICON),
        ] {
            let ic = icon(ids, d);
            kids.push(el(
                ids.next(),
                "button",
                vec![a(PART_ATTR, p), a("type", "button"), a("aria-label", label)],
                vec![ic],
            ));
        }
    } else {
        kids.push(el(
            ids.next(),
            "kbd",
            vec![a(PART_ATTR, part::KEY), a("aria-hidden", "true")],
            vec![txt(if scope == Scope::List { "/" } else { "Ctrl K" })],
        ));
    }
    el(ids.next(), "label", vec![a(PART_ATTR, part::FIELD)], kids)
}

/// Résultats de la portée Site : modèles d'un intertitre de groupe, d'un résultat (titre,
/// extrait), d'une section, et le message « aucun résultat ».
fn results(ids: &mut Ids, t: &Texts) -> Node {
    el(
        ids.next(),
        "div",
        vec![a(PART_ATTR, part::RESULTS)],
        vec![
            el(
                ids.next(),
                "p",
                vec![a(PART_ATTR, part::GROUP)],
                vec![txt(&t.group)],
            ),
            el(
                ids.next(),
                "a",
                vec![a(PART_ATTR, part::RESULT), a("href", "#")],
                vec![
                    el(
                        ids.next(),
                        "span",
                        vec![a(PART_ATTR, part::RESULT_TITLE)],
                        vec![txt(&t.title)],
                    ),
                    el(
                        ids.next(),
                        "span",
                        vec![a(PART_ATTR, part::RESULT_EXCERPT)],
                        vec![txt(&t.excerpt)],
                    ),
                ],
            ),
            el(
                ids.next(),
                "a",
                vec![a(PART_ATTR, part::SECTION), a("href", "#")],
                vec![txt(&t.section)],
            ),
            empty(ids, t),
        ],
    )
}

fn empty(ids: &mut Ids, t: &Texts) -> Node {
    el(
        ids.next(),
        "p",
        vec![a(PART_ATTR, part::EMPTY), a("role", "status")],
        vec![txt(&t.empty)],
    )
}

fn open_button(ids: &mut Ids, t: &Texts) -> Node {
    let ic = icon(ids, SEARCH_ICON);
    el(
        ids.next(),
        "button",
        vec![
            a(PART_ATTR, part::OPEN),
            a("type", "button"),
            a("aria-haspopup", "dialog"),
        ],
        vec![
            ic,
            el(ids.next(), "span", vec![], vec![txt(&t.open)]),
            el(
                ids.next(),
                "kbd",
                vec![a(PART_ATTR, part::KEY), a("aria-hidden", "true")],
                vec![txt("Ctrl K")],
            ),
        ],
    )
}

/// Contenu de la boîte de l'outil (`panel`) pour une portée.
fn panel_children(ids: &mut Ids, scope: Scope, t: &Texts) -> Vec<Node> {
    let mut kids = vec![field(ids, scope, t)];
    match scope {
        Scope::Site => kids.push(results(ids, t)),
        Scope::List | Scope::Page => kids.push(empty(ids, t)),
    }
    kids
}

/// Nouvel élément « Search » (Insertion › Interactive) : portée Site, allure Field.
pub fn node(site: &Site, text: &str) -> Node {
    node_with(site, text, Scope::Site, Look::Field)
}

pub fn node_with(site: &Site, text: &str, scope: Scope, look: Look) -> Node {
    let t = Texts::parse(text);
    let mut ids = Ids(site.node_ids());
    let mut s = Search::new(scope);
    s.look = look;
    let mut attrs = vec![a(BASE_ATTR, "search")];
    for (k, v) in s.attrs() {
        if let Some(v) = v {
            attrs.push(a(k, &v));
        }
    }
    let mut kids = Vec::new();
    if look == Look::Window {
        kids.push(open_button(&mut ids, &t));
    }
    let panel_kids = panel_children(&mut ids, scope, &t);
    kids.push(el(
        ids.next(),
        "div",
        vec![a(PART_ATTR, part::PANEL)],
        panel_kids,
    ));
    el(ids.next(), "div", attrs, kids)
}

fn part_of(n: &Node) -> Option<&str> {
    n.attr(PART_ATTR).flatten()
}

fn children(n: &Node) -> &[Node] {
    match n {
        Node::Element { children, .. } => children,
        _ => &[],
    }
}

fn id_of(n: &Node) -> Option<String> {
    revel_model::ids::node_id(n).map(str::to_string)
}

/// Réglages lus sur l'élément.
pub fn read(site: &Site, root: &Target) -> Result<Search, EditError> {
    let n = address::node(site, root)?;
    Search::read(&|k| n.attr(k).map(|v| v.unwrap_or("").to_string()))
        .ok_or_else(|| EditError::NotFound("search".into()))
}

/// Attributs changés pour passer des réglages `from` à `to`.
fn diff(root: &Target, from: &Search, to: &Search) -> Vec<Command> {
    let before: Vec<_> = from.attrs();
    to.attrs()
        .into_iter()
        .zip(before)
        .filter(|((_, v), (_, b))| v != b)
        .map(|((k, v), _)| match v {
            Some(v) => Command::SetAttr {
                at: root.clone(),
                name: k.into(),
                value: Some(v),
            },
            None => Command::RemoveAttr {
                at: root.clone(),
                name: k.into(),
            },
        })
        .collect()
}

/// Change des réglages (ni la portée ni l'allure : voir [`set_scope`], [`set_look`]).
pub fn set(site: &Site, root: &Target, f: impl FnOnce(&mut Search)) -> Result<Command, EditError> {
    let from = read(site, root)?;
    let mut to = from.clone();
    f(&mut to);
    to.scope = from.scope;
    to.look = from.look;
    Ok(Command::Batch {
        commands: diff(root, &from, &to),
    })
}

/// Textes gardés d'une structure à l'autre : saisie, « aucun résultat », bouton.
fn kept_texts(root: &Node, t: &mut Texts) {
    fn find<'a>(n: &'a Node, p: &str) -> Option<&'a Node> {
        if part_of(n) == Some(p) {
            return Some(n);
        }
        children(n).iter().find_map(|c| find(c, p))
    }
    let text = |n: &Node| {
        children(n).iter().find_map(|c| match c {
            Node::Text { text } if !text.trim().is_empty() => Some(text.trim().to_string()),
            _ => None,
        })
    };
    if let Some(i) = find(root, part::INPUT).and_then(|i| i.attr("placeholder").flatten()) {
        t.placeholder = i.to_string();
    }
    if let Some(e) = find(root, part::EMPTY).and_then(text) {
        t.empty = e;
    }
    if let Some(o) = find(root, part::OPEN).and_then(|o| {
        children(o)
            .iter()
            .find(|c| matches!(c, Node::Element { tag, .. } if tag == "span"))
            .and_then(text)
    }) {
        t.open = o;
    }
}

/// Change la portée : contenu de la boîte refait pour la portée (textes gardés), réglages de la
/// portée par défaut (allure et couleurs gardées), liste et filtres déliés.
pub fn set_scope(
    site: &Site,
    root: &Target,
    scope: Scope,
    text: &str,
) -> Result<Command, EditError> {
    let from = read(site, root)?;
    if from.scope == scope {
        return Ok(Command::Batch {
            commands: Vec::new(),
        });
    }
    let n = address::node(site, root)?;
    let mut t = Texts::parse(text);
    kept_texts(n, &mut t);
    let mut to = Search::new(scope);
    to.look = from.look;
    to.mark = from.mark.clone();
    to.active = from.active.clone();
    to.preview = from.preview.clone();
    let mut cmds = Vec::new();
    // Ancienne liste démarquée.
    if from.list.is_some() {
        cmds.extend(unbind_list(site, root, &from)?);
    }
    cmds.extend(diff(root, &from, &to));
    let mut ids = Ids(site.node_ids());
    let panel = children(n)
        .iter()
        .find(|c| part_of(c) == Some(part::PANEL))
        .and_then(id_of)
        .ok_or(EditError::NoBranch)?;
    let panel_at = Target {
        owner: root.owner.clone(),
        node: panel,
    };
    let inside = Parent::of(&panel_at, Branch::Children);
    let count = children(address::node(site, &panel_at)?).len();
    for i in (0..count).rev() {
        cmds.push(Command::RemoveAt {
            parent: inside.clone(),
            index: i,
        });
    }
    for (i, k) in panel_children(&mut ids, scope, &t).into_iter().enumerate() {
        cmds.push(Command::Insert {
            parent: inside.clone(),
            index: i,
            node: k,
        });
    }
    Ok(Command::Batch { commands: cmds })
}

/// Change l'allure : bouton d'ouverture ajouté (« Window ») ou retiré.
pub fn set_look(site: &Site, root: &Target, look: Look, text: &str) -> Result<Command, EditError> {
    let from = read(site, root)?;
    let n = address::node(site, root)?;
    let mut to = from.clone();
    to.look = look;
    let mut cmds = diff(root, &from, &to);
    let open = children(n)
        .iter()
        .position(|c| part_of(c) == Some(part::OPEN));
    let inside = Parent::of(root, Branch::Children);
    match (look == Look::Window, open) {
        (true, None) => {
            let mut t = Texts::parse(text);
            kept_texts(n, &mut t);
            let mut ids = Ids(site.node_ids());
            cmds.push(Command::Insert {
                parent: inside,
                index: 0,
                node: open_button(&mut ids, &t),
            });
        }
        (false, Some(i)) => cmds.push(Command::RemoveAt {
            parent: inside,
            index: i,
        }),
        _ => {}
    }
    Ok(Command::Batch { commands: cmds })
}

/// Portée Liste : relie l'outil à une liste de la page (`each`) et aux champs lus : liste
/// marquée, texte cherché posé sur chaque contenu.
pub fn bind_list(
    site: &Site,
    root: &Target,
    each: &str,
    fields: &[String],
) -> Result<Command, EditError> {
    let from = read(site, root)?;
    let lst = listfilters::lists(site, &root.owner)
        .into_iter()
        .find(|l| l.each == each)
        .ok_or_else(|| EditError::NotFound(format!("liste {each}")))?;
    let mut cmds = Vec::new();
    if from.list.is_some() {
        cmds.extend(unbind_list(site, root, &from)?);
    }
    let name = from
        .list
        .clone()
        .unwrap_or_else(|| revel_model::slugify(&lst.collection));
    let mut to = from.clone();
    to.list = Some(name.clone());
    to.fields = fields.to_vec();
    cmds.extend(diff(root, &from, &to));
    let each_at = Target {
        owner: root.owner.clone(),
        node: lst.each.clone(),
    };
    let (parent, _) = address::locate(site, &each_at)?;
    let scope = parent.node.ok_or(EditError::NoBranch)?;
    cmds.push(Command::SetAttr {
        at: Target {
            owner: root.owner.clone(),
            node: scope,
        },
        name: m::SCOPE.into(),
        value: Some(name),
    });
    let value = format!(
        "{{{{ {} | search_text('{}') }}}}",
        lst.item,
        fields.join(",")
    );
    cmds.extend(item_attrs(site, &each_at, Some(&value))?);
    Ok(Command::Batch { commands: cmds })
}

/// Liste déliée : marque et textes retirés.
fn unbind_list(site: &Site, root: &Target, s: &Search) -> Result<Vec<Command>, EditError> {
    let Some(name) = &s.list else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    let body = address::body(site, &root.owner)?;
    let mut scopes: Vec<(String, Option<String>)> = Vec::new();
    fn walk(nodes: &[Node], name: &str, out: &mut Vec<(String, Option<String>)>) {
        for n in nodes {
            if n.attr(m::SCOPE).flatten() == Some(name)
                && let Some(id) = revel_model::ids::node_id(n)
            {
                let each = children(n)
                    .iter()
                    .find(|c| matches!(c, Node::Each { .. }))
                    .and_then(|c| revel_model::ids::node_id(c).map(str::to_string));
                out.push((id.to_string(), each));
            }
            for l in revel_model::ids::child_lists(n) {
                walk(l, name, out);
            }
        }
    }
    walk(body, name, &mut scopes);
    for (id, each) in scopes {
        out.push(Command::RemoveAttr {
            at: Target {
                owner: root.owner.clone(),
                node: id,
            },
            name: m::SCOPE.into(),
        });
        if let Some(e) = each {
            out.extend(item_attrs(
                site,
                &Target {
                    owner: root.owner.clone(),
                    node: e,
                },
                None,
            )?);
        }
    }
    Ok(out)
}

/// Texte cherché posé (ou retiré) sur la racine de chaque contenu de la liste.
fn item_attrs(site: &Site, each: &Target, value: Option<&str>) -> Result<Vec<Command>, EditError> {
    let Node::Each { children, .. } = address::node(site, each)? else {
        return Err(EditError::NoBranch);
    };
    let mut out = Vec::new();
    for c in children {
        let (Node::Element { id: Some(id), .. } | Node::Use { id: Some(id), .. }) = c else {
            continue;
        };
        let at = Target {
            owner: each.owner.clone(),
            node: id.clone(),
        };
        match value {
            Some(v) => out.push(Command::SetAttr {
                at,
                name: m::TEXT.into(),
                value: Some(v.into()),
            }),
            None if c.attr(m::TEXT).is_some() => out.push(Command::RemoveAttr {
                at,
                name: m::TEXT.into(),
            }),
            None => {}
        }
    }
    Ok(out)
}

/// Groupes de filtres de la page (paramètre de chacun) : boutons « List filters » qu'on peut
/// associer à une recherche de portée Liste.
pub fn filter_groups(site: &Site, root: &Target) -> Vec<String> {
    let Ok(body) = address::body(site, &root.owner) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    fn walk(nodes: &[Node], out: &mut Vec<String>) {
        for n in nodes {
            // Boutons d'une recherche du site : les siens, pas des filtres de liste.
            if n.attr(m::ATTR).is_some() {
                continue;
            }
            if let Some(p) = n
                .attr(listfilters::GROUP)
                .flatten()
                .filter(|p| !p.is_empty())
                && !out.iter().any(|x| x == p)
            {
                out.push(p.to_string());
            }
            for l in revel_model::ids::child_lists(n) {
                walk(l, out);
            }
        }
    }
    walk(body, &mut out);
    out
}

/// Portée Site : boutons de filtres tirés d'un champ des pages cherchées (`field`), posés dans la
/// boîte entre le champ et les résultats ; `None` : boutons retirés.
pub fn site_filters(
    site: &Site,
    root: &Target,
    field: Option<&str>,
    all_label: &str,
) -> Result<Command, EditError> {
    let from = read(site, root)?;
    let n = address::node(site, root)?;
    let panel = children(n)
        .iter()
        .find(|c| part_of(c) == Some(part::PANEL))
        .ok_or(EditError::NoBranch)?;
    let panel_at = Target {
        owner: root.owner.clone(),
        node: id_of(panel).ok_or(EditError::NoBranch)?,
    };
    let inside = Parent::of(&panel_at, Branch::Children);
    let mut cmds = Vec::new();
    // Groupe déjà là : retiré (refait ou supprimé).
    if let Some(i) = children(panel)
        .iter()
        .position(|c| c.attr(listfilters::GROUP).is_some())
    {
        cmds.push(Command::RemoveAt {
            parent: inside.clone(),
            index: i,
        });
    }
    let mut to = from.clone();
    match field {
        None => {
            to.filters = None;
            to.filter_field = None;
        }
        Some(f) => {
            let cols: Vec<String> = match &from.pages {
                m::Pages::Collections(c) => c.clone(),
                _ => site
                    .collections
                    .iter()
                    .filter(|c| c.fields.iter().any(|x| x.name == f) || c.fields.is_empty())
                    .map(|c| c.id.clone())
                    .collect(),
            };
            if cols.is_empty() {
                return Err(EditError::NotFound(format!("champ {f}")));
            }
            let base = if cols.len() == 1 {
                format!("collections.{}", cols[0])
            } else {
                format!(
                    "({})",
                    cols.iter()
                        .map(|c| format!("collections.{c}"))
                        .collect::<Vec<_>>()
                        .join(" + ")
                )
            };
            let param = revel_model::slugify(f);
            to.filters = Some(param.clone());
            to.filter_field = Some(f.to_string());
            let mut ids = Ids(site.node_ids());
            let button = |ids: &mut Ids, value: &str, text: Node| {
                el(
                    ids.next(),
                    "button",
                    vec![
                        a(PART_ATTR, "filter"),
                        a("type", "button"),
                        a(listfilters::BUTTON, value),
                    ],
                    vec![text],
                )
            };
            let all = button(&mut ids, "", txt(all_label));
            let b = button(
                &mut ids,
                "{{ v.value }}",
                Node::Out {
                    expr: "v.label".into(),
                },
            );
            let group = el(
                ids.next(),
                "div",
                vec![
                    a(BASE_ATTR, "filters"),
                    a(listfilters::GROUP, &param),
                    a(listfilters::FIELD, f),
                ],
                vec![
                    all,
                    Node::Each {
                        id: ids.next(),
                        expr: format!("{base} | filter_values(\"{f}\")"),
                        item: "v".into(),
                        children: vec![b],
                        empty: Vec::new(),
                    },
                ],
            );
            cmds.push(Command::Insert {
                parent: inside,
                index: 1,
                node: group,
            });
        }
    }
    let mut out = diff(root, &from, &to);
    out.extend(cmds);
    Ok(Command::Batch { commands: out })
}

/// Portée Liste : associe un groupe « List filters » de la page (`None` : délié).
pub fn link_filters(site: &Site, root: &Target, group: Option<&str>) -> Result<Command, EditError> {
    set(site, root, |s| s.filters = group.map(str::to_string))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::Owner;

    fn site_with(root: Node) -> Site {
        let mut s = Site::new("Essai", "en");
        let mut p: revel_model::Page =
            serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
                .unwrap();
        p.body = vec![root];
        s.pages.push(p);
        s
    }

    fn parts(n: &Node, out: &mut Vec<String>) {
        if let Some(p) = part_of(n) {
            out.push(p.to_string());
        }
        for c in children(n) {
            parts(c, out);
        }
    }

    #[test]
    fn structure_par_portee_et_allure() {
        let base = Site::new("Essai", "en");
        let n = node(&base, "Search the docs|No page found|Search");
        let mut p = Vec::new();
        parts(&n, &mut p);
        assert_eq!(
            p,
            [
                "panel",
                "field",
                "input",
                "key",
                "results",
                "group",
                "result",
                "result-title",
                "result-excerpt",
                "section",
                "empty"
            ]
        );
        assert_eq!(n.attr(m::ATTR), Some(Some("site")));
        assert_eq!(n.attr(BASE_ATTR), Some(Some("search")));
        let w = node_with(&base, "", Scope::Page, Look::Window);
        let mut p = Vec::new();
        parts(&w, &mut p);
        assert_eq!(
            p,
            [
                "open", "key", "panel", "field", "input", "count", "prev", "next", "empty"
            ]
        );
        // Allure Window par défaut d'une portée Page : écrite.
        assert_eq!(w.attr(m::LOOK), Some(Some("window")));
    }

    #[test]
    fn portee_allure_et_reglages() {
        let base = Site::new("Essai", "en");
        let n = node(&base, "Search the docs|No page found|Search");
        let id = id_of(&n).unwrap();
        let mut site = site_with(n);
        let root = Target {
            owner: Owner::Page("index".into()),
            node: id,
        };
        let run = |site: &mut Site, c: Command| crate::apply(site, &c).unwrap();
        let c = set(&site, &root, |s| {
            s.max = 12;
            s.options.push("group".into());
        })
        .unwrap();
        run(&mut site, c);
        let s = read(&site, &root).unwrap();
        assert_eq!((s.max, s.has("group")), (12, true));
        // Portée Page : boîte refaite, texte de la saisie gardé, réglages de la portée.
        let c = set_scope(&site, &root, Scope::Page, "").unwrap();
        run(&mut site, c);
        let s = read(&site, &root).unwrap();
        assert_eq!((s.scope, s.max, s.has("group")), (Scope::Page, 8, false));
        let n = address::node(&site, &root).unwrap();
        let mut p = Vec::new();
        parts(n, &mut p);
        assert!(p.contains(&"count".to_string()) && !p.contains(&"results".to_string()));
        let mut t = Texts::parse("");
        kept_texts(n, &mut t);
        assert_eq!(
            (t.placeholder.as_str(), t.empty.as_str()),
            ("Search the docs", "No page found")
        );
        // Allure Window : bouton ajouté, puis retiré.
        let c = set_look(&site, &root, Look::Window, "x|y|Find").unwrap();
        run(&mut site, c);
        let n = address::node(&site, &root).unwrap();
        assert_eq!(part_of(&children(n)[0]), Some("open"));
        let c = set_look(&site, &root, Look::Field, "").unwrap();
        run(&mut site, c);
        let n = address::node(&site, &root).unwrap();
        assert_eq!(part_of(&children(n)[0]), Some("panel"));
        assert_eq!(read(&site, &root).unwrap().look, Look::Field);
    }
}
