//! Liste de collection (3.7) : la boucle d'une liste de contenus, réglée sans écrire
//! d'expression (comme la « Collection List » de Webflow) : collection, filtre, tri, nombre.
//!
//! La boucle porte une expression lisible et modifiable à la main :
//! `(collections.projets | selectattr("data.une") | sort(attribute="date", reverse=true))[:3]`.
//! [`Query::parse`] relit seulement cette forme ; une autre expression reste une liste calculée.

use serde::{Deserialize, Serialize};

/// Réglages d'une liste de collection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Query {
    /// Identifiant de la collection (`collections.<id>`).
    pub collection: String,
    /// Autres collections lues à la suite (contenus de plusieurs collections, dans l'ordre des
    /// collections : `(collections.projets + collections.actualites)`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
    /// Filtre : chemin dans le contenu (`data.categorie`) et valeur attendue (expression
    /// littérale : `"design"`, `true`, `3`) ; sans valeur, le champ doit être vrai (rempli).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<(String, Option<String>)>,
    /// Tri : chemin (`date`, `data.title`) et ordre décroissant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<(String, bool)>,
    /// Nombre maximal de contenus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
    /// Contenus sautés au début (« Start at » de Webflow) : la liste commence au contenu
    /// `offset + 1` ; une seconde liste reprend où la première s'arrête (D-171).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset: usize,
    /// Sans le contenu affiché par la page (« autres projets » sur la page d'un projet).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exclude_current: bool,
    /// Contenus choisis à la main (identifiants `data.slug`), dans l'ordre affiché ; vide :
    /// tous les contenus.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pick: Vec<String>,
    /// Filtre « contient » : chemin d'un champ liste (`data.expertises`) et valeur cherchée
    /// (expression : `slug`, `page.fileSlug`, `"design"`) ; les projets d'une expertise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contains: Option<(String, String)>,
    /// Contenus mis en premier, puis les autres dans l'ordre de la liste : champ du contenu
    /// affiché (`suggestions`) ou contenus choisis (`["a", "b"]`) ; avec un nombre maximal, les
    /// plus récents complètent les choisis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// Contenus mis en premier seulement s'ils remplissent la liste (nombre maximal atteint) ;
    /// sinon la liste ordinaire.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub first_full: bool,
    /// Contenu voisin de celui de la page (outil « Previous / Next », D-218) : liste d'un seul
    /// contenu, celui qui précède ou suit dans l'ordre de la collection (vide aux extrémités,
    /// sauf en boucle). Les autres réglages ne s'y appliquent pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neighbor: Option<Neighbor>,
}

/// Contenu voisin (D-218).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Neighbor {
    /// Suivant (sinon précédent).
    pub next: bool,
    /// Du dernier au premier (et inversement) ; sinon rien aux extrémités.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wrap: bool,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Contenus mis en premier écrits à la main : `["a", "b"]` -> identifiants.
pub fn first_picks(e: &str) -> Option<Vec<String>> {
    let inner = e.trim().strip_prefix('[')?.strip_suffix(']')?;
    split_top(inner, ',')
        .iter()
        .filter(|x| !x.is_empty())
        .map(|x| crate::canvas::literal(x))
        .collect()
}

/// Liste écrite des contenus mis en premier.
pub fn first_expr(picks: &[String]) -> String {
    let list: Vec<String> = picks.iter().map(|p| crate::canvas::quote(p)).collect();
    format!("[{}]", list.join(", "))
}

fn ident(s: &str) -> bool {
    let mut cs = s.chars();
    cs.next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && cs.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Chemin dans un contenu : identifiants séparés par des points.
pub fn valid_path(p: &str) -> bool {
    !p.is_empty() && p.split('.').all(ident)
}

/// Découpe `s` sur `sep` hors des guillemets et des parenthèses.
fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut esc = false;
    for c in s.chars() {
        if let Some(q) = quote {
            cur.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => {
                quote = Some(c);
                cur.push(c);
            }
            '(' | '[' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' => {
                depth -= 1;
                cur.push(c);
            }
            c if c == sep && depth == 0 => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|p| p.trim().to_string()).collect()
}

/// Parenthèses et crochets équilibrés hors des guillemets.
fn balanced(s: &str) -> bool {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut esc = false;
    for c in s.chars() {
        if let Some(q) = quote {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' | '[' => depth += 1,
            ')' | ']' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0 && quote.is_none()
}

/// Valeur littérale (texte entre guillemets, nombre, booléen).
fn literal_value(v: &str) -> bool {
    let v = v.trim();
    crate::canvas::literal(v).is_some() || matches!(v, "true" | "false") || v.parse::<f64>().is_ok()
}

impl Query {
    /// Identifiant de la source : la collection, ou les collections jointes par `+`
    /// (`projets+actualites`) quand la liste en lit plusieurs.
    pub fn key(&self) -> String {
        std::iter::once(self.collection.as_str())
            .chain(self.also.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join("+")
    }

    /// Expression de la boucle.
    pub fn to_expr(&self) -> String {
        let one = |id: &str| {
            if ident(id) {
                format!("collections.{id}")
            } else {
                format!("collections[{}]", crate::canvas::quote(id))
            }
        };
        let base = if self.also.is_empty() {
            one(&self.collection)
        } else {
            let all: Vec<String> = std::iter::once(&self.collection)
                .chain(&self.also)
                .map(|c| one(c))
                .collect();
            format!("({})", all.join(" + "))
        };
        let mut e = base;
        if let Some(n) = self.neighbor {
            let dir = if n.next { "next" } else { "previous" };
            let wrap = if n.wrap { ", true" } else { "" };
            let filter = match &self.filter {
                Some((path, Some(v))) => format!(
                    " | selectattr({}, \"equalto\", {v})",
                    crate::canvas::quote(path)
                ),
                Some((path, None)) => format!(" | selectattr({})", crate::canvas::quote(path)),
                None => String::new(),
            };
            return format!(
                "{}{filter} | neighbor(page, \"{dir}\"{wrap})",
                one(&self.collection)
            );
        }
        if !self.pick.is_empty() {
            let list: Vec<String> = self.pick.iter().map(|p| crate::canvas::quote(p)).collect();
            e.push_str(&format!(" | by_slugs([{}])", list.join(", ")));
        }
        if let Some((path, value)) = &self.filter {
            match value {
                Some(v) => e.push_str(&format!(
                    " | selectattr({}, \"equalto\", {v})",
                    crate::canvas::quote(path)
                )),
                None => e.push_str(&format!(" | selectattr({})", crate::canvas::quote(path))),
            }
        }
        if let Some((path, value)) = &self.contains {
            e.push_str(&format!(
                " | where_contains({}, {value})",
                crate::canvas::quote(path)
            ));
        }
        // Sans le contenu affiché : retiré de la liste, sauf s'il est choisi pour être mis en
        // premier (un contenu choisi l'emporte : `pick_first(…, page.url)` ne le retire que des
        // contenus qui complètent).
        if self.exclude_current && self.first.is_none() {
            e.push_str(" | without(page.url)");
        }
        if let Some((path, desc)) = &self.sort {
            if *desc {
                e.push_str(&format!(
                    " | sort(attribute={}, reverse=true)",
                    crate::canvas::quote(path)
                ));
            } else {
                e.push_str(&format!(
                    " | sort(attribute={})",
                    crate::canvas::quote(path)
                ));
            }
        }
        if let Some(f) = &self.first {
            match (self.first_full, self.limit, self.exclude_current) {
                (true, Some(n), false) => e.push_str(&format!(" | pick_first({f}, {n})")),
                (true, Some(n), true) => e.push_str(&format!(" | pick_first({f}, {n}, page.url)")),
                (_, _, true) => e.push_str(&format!(" | pick_first({f}, 0, page.url)")),
                _ => e.push_str(&format!(" | pick_first({f})")),
            }
        }
        match (self.offset, self.limit) {
            (0, Some(n)) => format!("({e})[:{n}]"),
            (0, None) => e,
            (o, Some(n)) => format!("({e})[{o}:{}]", o + n),
            (o, None) => format!("({e})[{o}:]"),
        }
    }

    /// Réglages d'une expression écrite par [`Query::to_expr`] ; `None` pour une autre forme.
    pub fn parse(expr: &str) -> Option<Query> {
        let mut e = expr.trim().to_string();
        let mut limit = None;
        let mut offset = 0;
        // Tranche finale : `(…)[:n]`, `(…)[a:b]` ou `(…)[a:]`.
        if e.starts_with('(')
            && e.ends_with(']')
            && let Some(i) = e.rfind(")[")
        {
            let (a, b) = e[i + 2..e.len() - 1].split_once(':')?;
            let (a, b) = (a.trim(), b.trim());
            let start = if a.is_empty() {
                0
            } else {
                a.parse::<usize>().ok()?
            };
            let end = if b.is_empty() {
                None
            } else {
                Some(b.parse::<usize>().ok()?)
            };
            if end.is_some_and(|n| n <= start) || (start == 0 && end.is_none()) {
                return None;
            }
            let inner = e[1..i].to_string();
            // La parenthèse ouvrante répond à celle qui précède la tranche.
            if !balanced(&inner) {
                return None;
            }
            offset = start;
            limit = end.map(|n| n - start);
            e = inner;
        }
        let parts = split_top(&e, '|');
        let (base, filters) = parts.split_first()?;
        let one = |b: &str| -> Option<String> {
            let b = b.trim();
            if let Some(id) = b.strip_prefix("collections.") {
                ident(id).then(|| id.to_string())
            } else {
                let inner = b.strip_prefix("collections[")?.strip_suffix(']')?;
                crate::canvas::literal(inner)
            }
        };
        // Plusieurs collections : `(collections.a + collections.b)`.
        let mut ids: Vec<String> = match base
            .strip_prefix('(')
            .and_then(|b| b.strip_suffix(')'))
            .filter(|b| balanced(b) && b.contains('+'))
        {
            Some(inner) => split_top(inner, '+')
                .iter()
                .map(|b| one(b))
                .collect::<Option<Vec<_>>>()?,
            None => vec![one(base)?],
        };
        let collection = ids.remove(0);
        let mut q = Query {
            collection,
            also: ids,
            limit,
            offset,
            ..Default::default()
        };
        let last = filters.len().saturating_sub(1);
        for (fi, f) in filters.iter().enumerate() {
            let (name, args) = f.split_once('(')?;
            let args = args.strip_suffix(')')?;
            let args = split_top(args, ',');
            match name.trim() {
                // Seul filtre, ou après un `selectattr` (manuels de plusieurs apps dans une même
                // collection : voisin parmi les contenus de l'app, D-236), sur une seule collection.
                "neighbor"
                    if (filters.len() == 1
                        || (filters.len() == 2 && fi == 1 && q.filter.is_some()))
                        && q.also.is_empty()
                        && q.limit.is_none()
                        && q.offset == 0
                        && (2..=3).contains(&args.len())
                        && args[0].trim() == "page" =>
                {
                    let next = match crate::canvas::literal(&args[1]).as_deref() {
                        Some("next") => true,
                        Some("previous") => false,
                        _ => return None,
                    };
                    let wrap = match args.get(2).map(|a| a.trim()) {
                        None | Some("false") => false,
                        Some("true") => true,
                        _ => return None,
                    };
                    q.neighbor = Some(Neighbor { next, wrap });
                }
                "by_slugs"
                    if q.pick.is_empty()
                        && q.filter.is_none()
                        && q.sort.is_none()
                        && !q.exclude_current
                        && args.len() == 1 =>
                {
                    let inner = args[0].trim().strip_prefix('[')?.strip_suffix(']')?;
                    let picks: Option<Vec<String>> = split_top(inner, ',')
                        .iter()
                        .filter(|x| !x.is_empty())
                        .map(|x| crate::canvas::literal(x))
                        .collect();
                    q.pick = picks?;
                    if q.pick.is_empty() {
                        return None;
                    }
                }
                "selectattr"
                    if q.filter.is_none()
                        && q.sort.is_none()
                        && !q.exclude_current
                        && q.first.is_none() =>
                {
                    let path = crate::canvas::literal(args.first()?)?;
                    if !valid_path(&path) {
                        return None;
                    }
                    let value = match args.as_slice() {
                        [_] => None,
                        [_, test, v]
                            if crate::canvas::literal(test).as_deref() == Some("equalto")
                                && literal_value(v) =>
                        {
                            Some(v.trim().to_string())
                        }
                        _ => return None,
                    };
                    q.filter = Some((path, value));
                }
                "where_contains"
                    if q.contains.is_none()
                        && q.first.is_none()
                        && q.sort.is_none()
                        && !q.exclude_current
                        && args.len() == 2 =>
                {
                    let path = crate::canvas::literal(&args[0])?;
                    let v = args[1].trim();
                    if !valid_path(&path) || !(literal_value(v) || valid_path(v)) {
                        return None;
                    }
                    q.contains = Some((path, v.to_string()));
                }
                "without"
                    if !q.exclude_current
                        && q.first.is_none()
                        && q.sort.is_none()
                        && args.len() == 1
                        && args[0] == "page.url" =>
                {
                    q.exclude_current = true;
                }
                "pick_first" if q.first.is_none() && (1..=3).contains(&args.len()) => {
                    let a = args[0].trim();
                    if !(valid_path(a) || first_picks(a).is_some()) {
                        return None;
                    }
                    q.first = Some(a.to_string());
                    if let Some(n) = args.get(1) {
                        // Minimum : le nombre maximal de la liste (relu après) ; 0 : aucun.
                        let n = n.trim().parse::<usize>().ok()?;
                        q.first_full = n > 0;
                    }
                    // Sans le contenu affiché (sauf s'il est choisi).
                    if let Some(x) = args.get(2) {
                        if x.trim() != "page.url" || q.exclude_current {
                            return None;
                        }
                        q.exclude_current = true;
                    }
                }
                // Nombre maximal écrit en filtre (`| limit(6)`, listes écrites à la main, D-189) :
                // en dernier seulement, pour garder le sens (tranche de la liste finale).
                "limit" if fi == last && q.limit.is_none() && q.offset == 0 && args.len() == 1 => {
                    let n = args[0].trim().parse::<usize>().ok().filter(|n| *n > 0)?;
                    q.limit = Some(n);
                }
                "sort" if q.sort.is_none() && q.first.is_none() => {
                    let mut path = None;
                    let mut desc = false;
                    for a in &args {
                        let (k, v) = a.split_once('=')?;
                        match (k.trim(), v.trim()) {
                            ("attribute", v) => path = Some(crate::canvas::literal(v)?),
                            ("reverse", "true") => desc = true,
                            ("reverse", "false") => desc = false,
                            _ => return None,
                        }
                    }
                    let path = path?;
                    if !valid_path(&path) {
                        return None;
                    }
                    q.sort = Some((path, desc));
                }
                _ => return None,
            }
        }
        // `pick_first(f, n)` : n est le nombre maximal de la liste.
        if q.first_full {
            let n = q.limit?;
            if !e.contains(&format!(", {n})")) && !e.contains(&format!(", {n}, page.url)")) {
                return None;
            }
        }
        Some(q)
    }
}

/// Liste tirée d'un champ du contenu (liste dans une liste, comme une liste de collection de
/// Webflow sur un champ « référence multiple ») : valeurs du champ (`item.data.tags`), ou contenus
/// d'une collection désignés par leurs adresses (`collections.expertises |
/// by_slugs(item.data.expertises)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldList {
    Values { field: String },
    Refs { collection: String, field: String },
}

impl FieldList {
    pub fn to_expr(&self) -> String {
        match self {
            Self::Values { field } => field.clone(),
            Self::Refs { collection, field } => {
                format!("collections.{collection} | by_slugs({field})")
            }
        }
    }

    /// Forme écrite par [`FieldList::to_expr`] ; `None` pour une autre expression.
    pub fn parse(expr: &str) -> Option<FieldList> {
        let e = expr.trim();
        if let Some((base, f)) = e.split_once('|') {
            let id = base.trim().strip_prefix("collections.")?;
            let field = f
                .trim()
                .strip_prefix("by_slugs(")?
                .strip_suffix(')')?
                .trim();
            return (ident(id) && valid_path(field)).then(|| FieldList::Refs {
                collection: id.to_string(),
                field: field.to_string(),
            });
        }
        (valid_path(e) && !e.starts_with("collections.") && e != "collections").then(|| {
            FieldList::Values {
                field: e.to_string(),
            }
        })
    }
}

/// Lien vers le contenu voisin d'une collection, sur la page d'un contenu :
/// `(collections.modeles | getNextCollectionItem(page, true)).url` ; du dernier contenu au
/// premier (et inversement). Rend la collection et `true` pour le suivant.
pub fn neighbor_link(e: &str) -> Option<(String, bool)> {
    let e = e.trim().strip_prefix('(')?;
    let (inner, rest) = e.rsplit_once(')')?;
    if rest.trim() != ".url" {
        return None;
    }
    let (col, f) = inner.split_once('|')?;
    let col = col.trim().strip_prefix("collections.")?;
    if col.is_empty()
        || !col
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    let next = match f.trim() {
        "getNextCollectionItem(page, true)" => true,
        "getPreviousCollectionItem(page, true)" => false,
        _ => return None,
    };
    Some((col.to_string(), next))
}

/// Expression du lien vers le contenu voisin (voir [`neighbor_link`]).
pub fn neighbor_expr(collection: &str, next: bool) -> String {
    let f = if next {
        "getNextCollectionItem"
    } else {
        "getPreviousCollectionItem"
    };
    format!("(collections.{collection} | {f}(page, true)).url")
}

/// Contenu choisi d'une propriété « Contenu » (`collections.marques | by_slug("alunites")`,
/// D-174) : collection et identifiant.
pub fn entry_slug(expr: &str) -> Option<(String, String)> {
    let e = expr.trim();
    let (head, tail) = e.split_once('|')?;
    let col = head.trim().strip_prefix("collections.")?;
    let arg = tail.trim().strip_prefix("by_slug(")?.strip_suffix(')')?;
    let slug = crate::canvas::literal(arg.trim())?;
    (!col.is_empty()
        && col
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-'))
    .then(|| (col.to_string(), slug))
}

/// Contenu choisi hors d'une liste, tel que l'écrit la section « Contenu » d'une utilisation
/// (D-191) : `(collections.c | by_slug("x"))` ou `((collections.c)[0])` : collection et
/// identifiant (`None` : le premier contenu).
pub fn chosen_entry(prefix: &str) -> Option<(String, Option<String>)> {
    let mut e = prefix.trim();
    if let Some(inner) = e.strip_prefix('(').and_then(|x| x.strip_suffix(')')) {
        e = inner.trim();
    }
    if let Some(head) = e.strip_suffix("[0]") {
        let c = head
            .trim()
            .strip_prefix('(')
            .and_then(|x| x.strip_suffix(')'))
            .unwrap_or(head.trim())
            .trim()
            .strip_prefix("collections.")?;
        return (!c.is_empty()
            && c.chars()
                .all(|x| x.is_alphanumeric() || x == '_' || x == '-'))
        .then(|| (c.to_string(), None));
    }
    entry_slug(e).map(|(c, s)| (c, Some(s)))
}

/// Valeur lue dans un contenu choisi (D-191) : `(…).data.<champ>` ou `(…).url`, avec au plus un
/// champ de repli (`((…).data.a or (…).data.b)`) et une écriture de date
/// ([`crate::dates::FORMATS`]). Collection et champs lus (`url` pour l'adresse).
pub fn chosen_read(expr: &str) -> Option<(String, Vec<String>)> {
    let one = |x: &str| -> Option<(String, String)> {
        let x = x.trim();
        let (prefix, field) = if let Some(p) = x.strip_suffix(".url") {
            (p, "url".to_string())
        } else {
            let (p, f) = x.rsplit_once(".data.")?;
            if f.is_empty() || !f.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return None;
            }
            (p, f.to_string())
        };
        let (col, _) = chosen_entry(prefix)?;
        Some((col, field))
    };
    let read = |core: &str| -> Option<(String, Vec<String>)> {
        let core = core.trim();
        if let Some((c, f)) = one(core) {
            return Some((c, vec![f]));
        }
        let inner = core.strip_prefix('(')?.strip_suffix(')')?;
        let (a, b) = inner.split_once(" or ")?;
        let (ca, fa) = one(a)?;
        let (cb, fb) = one(b)?;
        (ca == cb).then(|| (ca, vec![fa, fb]))
    };
    let e = expr.trim();
    if let Some(r) = read(e) {
        return Some(r);
    }
    // Écriture de date après le dernier `|`.
    let (h, t) = e.rsplit_once('|')?;
    crate::dates::format_of(t.trim())?;
    read(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Valeurs d'un contenu choisi écrites par la section « Contenu » (D-191).
    #[test]
    fn contenu_choisi_lu() {
        let p = "(collections.marques | by_slug(\"acme\"))";
        assert_eq!(
            chosen_read(&format!("{p}.data.accroche")),
            Some(("marques".into(), vec!["accroche".into()]))
        );
        assert_eq!(
            chosen_read(&format!("{p}.url")),
            Some(("marques".into(), vec!["url".into()]))
        );
        assert_eq!(
            chosen_read("((collections.projets)[0]).data.date | date_text(locale, \"long\")"),
            Some(("projets".into(), vec!["date".into()]))
        );
        assert_eq!(
            chosen_read(&format!("({p}.data.a or {p}.data.b)")),
            Some(("marques".into(), vec!["a".into(), "b".into()]))
        );
        assert!(chosen_read(&format!("{p}.data.a | upper")).is_none());
        assert!(chosen_read("(collections.marques | first).data.a").is_none());
        assert!(chosen_read("item.data.a").is_none());
    }

    #[test]
    fn contenu_voisin() {
        for (e, next, wrap) in [
            ("collections.pieces | neighbor(page, \"next\")", true, false),
            (
                "collections.pieces | neighbor(page, \"previous\", true)",
                false,
                true,
            ),
        ] {
            let q = Query::parse(e).unwrap();
            assert_eq!(q.collection, "pieces");
            assert_eq!(q.neighbor, Some(Neighbor { next, wrap }));
            assert_eq!(q.to_expr(), e);
            assert_eq!(q.key(), "pieces");
        }
        // Avec d'autres filtres, ou une autre forme : pas un voisin réglable.
        // D-236 : voisin parmi les contenus filtrés (manuels de plusieurs apps), relu à l'identique.
        for e in [
            r#"collections.manuals | selectattr("data.app", "equalto", "revel") | neighbor(page, "next")"#,
            r#"collections.manuals | selectattr("data.app", "equalto", "cleis") | neighbor(page, "previous", true)"#,
            r#"collections.a | selectattr("data.une") | neighbor(page, "next")"#,
        ] {
            let q = Query::parse(e).unwrap_or_else(|| panic!("{e}"));
            assert!(q.neighbor.is_some() && q.filter.is_some());
            assert_eq!(q.to_expr(), e);
        }
        assert!(
            Query::parse(r#"collections.a | neighbor(page, "next") | selectattr("data.x")"#)
                .is_none()
        );
        assert!(
            Query::parse(r#"collections.a | sort(attribute="date") | neighbor(page, "next")"#)
                .is_none()
        );
        assert!(Query::parse("collections.a | neighbor(page, \"up\")").is_none());
        assert!(Query::parse("collections.a | neighbor(page.url, \"next\")").is_none());
        assert!(
            Query::parse("collections.a | without(page.url) | neighbor(page, \"next\")").is_none()
        );
    }

    #[test]
    fn lien_vers_le_contenu_voisin() {
        let e = neighbor_expr("modeles", true);
        assert_eq!(
            e,
            "(collections.modeles | getNextCollectionItem(page, true)).url"
        );
        assert_eq!(neighbor_link(&e), Some(("modeles".into(), true)));
        assert_eq!(
            neighbor_link(&neighbor_expr("modeles", false)),
            Some(("modeles".into(), false))
        );
        assert_eq!(
            neighbor_link("(collections.a | getNextCollectionItem(page)).url"),
            None
        );
        assert_eq!(
            neighbor_link("collections.a | getNextCollectionItem(page, true)"),
            None
        );
    }

    #[test]
    fn nombre_ecrit_en_filtre() {
        let q = Query::parse("collections.projets | limit(6)").unwrap();
        assert_eq!((q.collection.as_str(), q.limit), ("projets", Some(6)));
        // Rendu sous la forme de Revel : même liste.
        assert_eq!(Query::parse(&q.to_expr()), Some(q));
        // Pas en dernier, ou nombre invalide : liste laissée telle quelle.
        assert!(
            Query::parse("collections.projets | limit(6) | sort(attribute=\"date\")").is_none()
        );
        assert!(Query::parse("collections.projets | limit(0)").is_none());
        assert!(Query::parse("collections.projets | limit(n)").is_none());
    }

    #[test]
    fn aller_retour() {
        let qs = [
            Query {
                collection: "projets".into(),
                ..Default::default()
            },
            Query {
                collection: "projets".into(),
                filter: Some(("data.une".into(), None)),
                sort: Some(("date".into(), true)),
                limit: Some(3),
                exclude_current: false,
                pick: Vec::new(),
                contains: None,
                first: None,
                first_full: false,
                neighbor: None,
                offset: 0,
                also: Vec::new(),
            },
            Query {
                collection: "actualites-fr".into(),
                filter: Some(("data.categorie".into(), Some("\"design, web\"".into()))),
                sort: Some(("data.title".into(), false)),
                limit: None,
                exclude_current: false,
                pick: Vec::new(),
                contains: None,
                first: None,
                first_full: false,
                neighbor: None,
                offset: 0,
                also: Vec::new(),
            },
            Query {
                collection: "projets".into(),
                sort: Some(("date".into(), true)),
                limit: Some(3),
                exclude_current: true,
                ..Default::default()
            },
            // Contenus de deux collections, choisis à la main.
            Query {
                collection: "projets".into(),
                also: vec!["actualites".into()],
                pick: vec!["showreel".into(), "voeux-2026".into()],
                ..Default::default()
            },
            // Contenus choisis à la main, dans l'ordre.
            Query {
                collection: "projets".into(),
                pick: vec!["showreel".into(), "voeux-2026".into()],
                limit: Some(1),
                ..Default::default()
            },
            // Projets d'une expertise (modèle de page d'expertise).
            Query {
                collection: "projets".into(),
                contains: Some(("data.expertises".into(), "slug".into())),
                sort: Some(("date".into(), true)),
                limit: Some(3),
                ..Default::default()
            },
            // Suggestions du contenu affiché, complétées par les plus récents.
            Query {
                collection: "projets".into(),
                sort: Some(("date".into(), true)),
                exclude_current: true,
                first: Some("suggestions".into()),
                limit: Some(3),
                ..Default::default()
            },
            Query {
                collection: "projets".into(),
                sort: Some(("date".into(), true)),
                exclude_current: true,
                first: Some("suggestions".into()),
                first_full: true,
                limit: Some(3),
                ..Default::default()
            },
            Query {
                collection: "actus".into(),
                first: Some(first_expr(&["a".into(), "b".into()])),
                limit: Some(3),
                ..Default::default()
            },
        ];
        for q in qs {
            let e = q.to_expr();
            assert_eq!(Query::parse(&e).as_ref(), Some(&q), "{e}");
        }
        assert_eq!(
            Query::parse(r#"(collections.projets + collections.actualites) | by_slugs(["a"])"#)
                .map(|q| (q.collection, q.also)),
            Some(("projets".into(), vec!["actualites".into()]))
        );
        assert_eq!(
            Query {
                collection: "projets".into(),
                filter: Some(("data.une".into(), None)),
                sort: Some(("date".into(), true)),
                limit: Some(3),
                exclude_current: false,
                pick: Vec::new(),
                contains: None,
                first: None,
                first_full: false,
                neighbor: None,
                also: Vec::new(),
                offset: 0,
            }
            .to_expr(),
            r#"(collections.projets | selectattr("data.une") | sort(attribute="date", reverse=true))[:3]"#
        );
        // D-171 : à partir du deuxième contenu, avec ou sans nombre maximal.
        let q = Query {
            collection: "actualites".into(),
            offset: 1,
            limit: Some(3),
            ..Default::default()
        };
        assert_eq!(q.to_expr(), "(collections.actualites)[1:4]");
        assert_eq!(Query::parse(&q.to_expr()), Some(q));
        let q = Query {
            collection: "actualites".into(),
            offset: 1,
            ..Default::default()
        };
        assert_eq!(q.to_expr(), "(collections.actualites)[1:]");
        assert_eq!(Query::parse(&q.to_expr()), Some(q));
        assert_eq!(Query::parse("(collections.actualites)[3:2]"), None);
        assert_eq!(Query::parse("(collections.actualites)[0:]"), None);
        for f in [
            FieldList::Values {
                field: "item.data.tags".into(),
            },
            FieldList::Refs {
                collection: "expertises".into(),
                field: "expertises".into(),
            },
        ] {
            assert_eq!(FieldList::parse(&f.to_expr()), Some(f.clone()));
        }
        assert_eq!(FieldList::parse("collections.projets"), None);
        assert_eq!(FieldList::parse("collections.a | by_slugs(x | y)"), None);
        for other in [
            "collections.projets | reverse",
            "home.featured",
            "(collections.a)[:x]",
            "collections.projets | sort(attribute=\"date\") | selectattr(\"data.x\")",
        ] {
            assert_eq!(Query::parse(other), None, "{other}");
        }
    }
}
