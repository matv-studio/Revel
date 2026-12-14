//! Outil « Search » (D-237) sur le site : script (`/assets/revel-search.js`), ajouté aux pages qui
//! portent l'outil, et index des pages par langue (`/assets/search-<langue>.json`), écrit quand une
//! recherche de portée Site existe. L'index ne lit que le contenu de la page : en-tête, menu et
//! pied, scripts, éléments marqués `data-revel-search-skip` et la recherche elle-même laissés de
//! côté ; pages `noindex` écartées.

use crate::OutputFile;
use revel_model::search as m;
use revel_model::{Node, Site};

/// Adresse du script dans le site.
pub const URL: &str = "/assets/revel-search.js";
/// Fonctions communes au site et à l'aperçu du canevas (`SR`).
pub const CORE: &str = include_str!("search.js");

/// Script du site : fonctions communes, outils de la page lancés.
pub fn script() -> String {
    crate::actions::strip(&format!(
        "(function () {{\n  \"use strict\";\n{CORE}\n  var st = document.createElement(\"style\");\n  st.textContent = \".rv-hide-q{{display:none!important}}.rv-search-lock{{overflow:hidden}}\";\n  document.head.appendChild(st);\n  window.__revelSearch = SR;\n  var go = function () {{ document.querySelectorAll(\"[data-revel-search]\").forEach(SR.init); }};\n  if (document.readyState === \"loading\") document.addEventListener(\"DOMContentLoaded\", go); else go();\n}})();\n"
    ))
}

/// Fonctions communes pour le canevas de l'éditeur (`window.__revelSearch`).
pub fn canvas_script() -> String {
    format!("window.__revelSearch=(function(){{\n{CORE}\nreturn SR;}})();\n")
}

/// La page contient l'outil.
pub fn uses(html: &str) -> bool {
    html.contains(" data-revel-search=\"")
}

/// Script ajouté avant `</head>` aux pages qui portent l'outil (pas dans le canevas sans scripts).
pub fn wire(html: String, scripts: bool) -> (String, bool) {
    if !uses(&html) {
        return (html, false);
    }
    if !scripts {
        return (html, true);
    }
    let code = format!("<script src=\"{URL}\" defer></script>");
    (crate::insert_before(&html, "</head>", &code, false), true)
}

pub fn script_file(used: bool, files: &mut Vec<OutputFile>) {
    if used {
        files.push(OutputFile {
            path: URL.trim_start_matches('/').to_string(),
            bytes: script().into_bytes(),
        });
    }
}

fn walk<'a>(nodes: &'a [Node], f: &mut impl FnMut(&'a Node)) {
    for n in nodes {
        f(n);
        for l in revel_model::ids::child_lists(n) {
            walk(l, f);
        }
    }
}

/// Recherche de portée Site dans le site (page, gabarit ou composant) et champs de ses filtres.
pub fn site_search(site: &Site) -> Option<Vec<String>> {
    let mut found = false;
    let mut fields: Vec<String> = Vec::new();
    let mut look = |nodes: &[Node]| {
        walk(nodes, &mut |n| {
            if n.attr(m::ATTR) == Some(Some("site")) {
                found = true;
                if let Some(f) = n
                    .attr(m::FILTER_FIELD)
                    .flatten()
                    .map(str::to_string)
                    .filter(|f| revel_model::valid_prop_name(f) && !fields.contains(f))
                {
                    fields.push(f);
                }
            }
        })
    };
    for p in &site.pages {
        look(&p.body);
    }
    for l in &site.layouts {
        look(&l.body);
    }
    for c in &site.components {
        look(&c.body);
    }
    found.then_some(fields)
}

/// Page lue pour l'index.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Doc {
    pub lang: String,
    pub url: String,
    pub title: String,
    pub description: String,
    /// Intertitres (identifiant, texte) : sous-résultats vers leur place.
    pub headings: Vec<(String, String)>,
    pub text: String,
    /// Textes alternatifs des images.
    pub alt: String,
    pub collection: Option<String>,
    /// Valeurs des champs des filtres (clés `slugify`).
    pub fields: Vec<(String, Vec<String>)>,
}

/// Texte de l'index au plus (par page).
const MAX_TEXT: usize = 30_000;

fn decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let end = tail.find(';').filter(|e| *e <= 10);
        let Some(e) = end else {
            out.push('&');
            rest = &tail[1..];
            continue;
        };
        let ent = &tail[1..e];
        let ch = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "nbsp" | "#160" => Some(' '),
            "rsquo" => Some('’'),
            "lsquo" => Some('‘'),
            "ldquo" => Some('“'),
            "rdquo" => Some('”'),
            "hellip" => Some('…'),
            "mdash" => Some('—'),
            "ndash" => Some('–'),
            _ => ent
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| ent.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &tail[e + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn attr_value(tag: &str, name: &str) -> Option<String> {
    let re = regex::Regex::new(&format!(
        r#"(?i)\s{}\s*=\s*(?:"([^"]*)"|'([^']*)')"#,
        regex::escape(name)
    ))
    .ok()?;
    re.captures(tag)
        .and_then(|c| c.get(1).or_else(|| c.get(2)))
        .map(|v| decode(v.as_str()))
}

fn has_attr(tag: &str, name: &str) -> bool {
    regex::Regex::new(&format!(r"(?i)\s{}(?:[\s=>/]|$)", regex::escape(name)))
        .map(|re| re.is_match(tag))
        .unwrap_or(false)
}

/// Lit une page produite : titre (`og:title`, sinon `<title>`), description, langue, puis le
/// contenu (zone `<main>` si la page en a une, sinon `<body>`), sans les parties laissées de côté.
pub fn extract(html: &str, url: &str) -> Option<Doc> {
    let lower = html.to_ascii_lowercase();
    if lower.contains("name=\"robots\"") && lower.contains("noindex") {
        let re = regex::Regex::new(r#"(?is)<meta\s[^>]*name="robots"[^>]*>"#).ok()?;
        if re
            .find_iter(html)
            .any(|m| m.as_str().to_ascii_lowercase().contains("noindex"))
        {
            return None;
        }
    }
    let head_end = lower.find("</head>").unwrap_or(0);
    let head = &html[..head_end];
    let lang = regex::Regex::new(r#"(?i)<html\b[^>]*\slang="([^"]*)""#)
        .ok()?
        .captures(html)
        .map(|c| c[1].to_string())
        .unwrap_or_default();
    let title = crate::meta_content(head, "og:title")
        .map(|t| decode(&t))
        .or_else(|| {
            regex::Regex::new(r"(?is)<title[^>]*>(.*?)</title>")
                .ok()?
                .captures(head)
                .map(|c| decode(&c[1]))
        })
        .map(|t| squash(&t))
        .unwrap_or_default();
    let description = crate::meta_content(head, "description")
        .map(|d| squash(&decode(&d)))
        .unwrap_or_default();
    let (start, end) = match (lower.find("<main"), lower.rfind("</main>")) {
        (Some(s), Some(e)) if s < e => (s, e),
        _ => (
            lower.find("<body").unwrap_or(head_end),
            lower.rfind("</body>").unwrap_or(html.len()),
        ),
    };
    let body = &html[start..end];
    let mut doc = Doc {
        lang,
        url: url.to_string(),
        title,
        description,
        ..Default::default()
    };
    read_body(body, &mut doc);
    Some(doc)
}

/// Contenu lu balise par balise : piles des éléments laissés de côté et de l'intertitre en cours.
fn read_body(body: &str, doc: &mut Doc) {
    const SKIP_TAGS: [&str; 9] = [
        "script", "style", "noscript", "template", "svg", "header", "nav", "footer", "iframe",
    ];
    let tag_re =
        regex::Regex::new(r"(?s)<(/?)([a-zA-Z][a-zA-Z0-9-]*)([^>]*)>|<!--.*?-->").expect("regex");
    let mut text = String::new();
    let mut alt = String::new();
    // Pile des éléments ouverts : (balise, laissé de côté).
    let mut stack: Vec<(String, bool)> = Vec::new();
    let mut skip = 0usize;
    let mut heading: Option<(String, String, String)> = None;
    let mut at = 0;
    let push_text = |t: &str, text: &mut String, heading: &mut Option<(String, String, String)>| {
        let t = decode(t);
        if t.trim().is_empty() {
            if !text.ends_with(' ') && !text.is_empty() {
                text.push(' ');
            }
            return;
        }
        if text.len() < MAX_TEXT {
            text.push_str(&t);
        }
        if let Some((_, _, h)) = heading.as_mut() {
            h.push_str(&t);
        }
    };
    for c in tag_re.captures_iter(body) {
        let whole = c.get(0).expect("match");
        if skip == 0 {
            push_text(&body[at..whole.start()], &mut text, &mut heading);
        }
        at = whole.end();
        let Some(name) = c.get(2) else { continue };
        let name = name.as_str().to_ascii_lowercase();
        let close = !c[1].is_empty();
        let attrs = c.get(3).map(|a| a.as_str()).unwrap_or("");
        let void = crate::html::VOID.contains(&name.as_str()) || attrs.trim_end().ends_with('/');
        if close {
            // Fermeture : jusqu'à l'élément de même balise (balisage mal fermé toléré).
            if let Some(i) = stack.iter().rposition(|(t, _)| *t == name) {
                for (_, sk) in stack.drain(i..) {
                    if sk {
                        skip = skip.saturating_sub(1);
                    }
                }
            }
            if matches!(name.as_str(), "h2" | "h3")
                && let Some((tag, id, h)) = heading.take()
                && tag == name
            {
                let h = squash(&h);
                if !id.is_empty() && !h.is_empty() && skip == 0 {
                    doc.headings.push((id, h));
                }
            }
            if !text.ends_with(' ') {
                text.push(' ');
            }
            continue;
        }
        if name == "img"
            && skip == 0
            && let Some(a) = attr_value(attrs, "alt").filter(|a| !a.trim().is_empty())
        {
            alt.push_str(&a);
            alt.push(' ');
        }
        if void {
            if name == "br" && !text.ends_with(' ') {
                text.push(' ');
            }
            continue;
        }
        let skipped = SKIP_TAGS.contains(&name.as_str())
            || has_attr(attrs, m::SKIP)
            || has_attr(attrs, m::ATTR)
            || has_attr(attrs, "hidden")
            || attr_value(attrs, "aria-hidden").as_deref() == Some("true")
            || attr_value(attrs, "data-revel-zone").is_some();
        if skipped {
            skip += 1;
        }
        stack.push((name.clone(), skipped));
        if matches!(name.as_str(), "h2" | "h3") && skip == 0 {
            heading = Some((
                name,
                attr_value(attrs, "id").unwrap_or_default(),
                String::new(),
            ));
        }
    }
    if skip == 0 {
        push_text(&body[at..], &mut text, &mut heading);
    }
    let mut t = squash(&text);
    if t.len() > MAX_TEXT {
        let mut cut = MAX_TEXT;
        while !t.is_char_boundary(cut) {
            cut -= 1;
        }
        t.truncate(cut);
    }
    doc.text = t;
    doc.alt = squash(&alt);
}

/// Libellé d'une collection dans les résultats regroupés (`case-studies` → « Case studies »).
fn label(id: &str) -> String {
    let s = id.replace(['-', '_'], " ");
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Index écrits, un par langue (`assets/search-<langue>.json`).
pub fn index_files(site: &Site, docs: &[Doc], files: &mut Vec<OutputFile>) {
    let mut langs: Vec<String> = docs.iter().map(|d| d.lang.clone()).collect();
    langs.sort();
    langs.dedup();
    let cols: serde_json::Map<String, serde_json::Value> = site
        .collections
        .iter()
        .map(|c| (c.id.clone(), serde_json::Value::String(label(&c.id))))
        .collect();
    for lang in langs {
        let pages: Vec<serde_json::Value> = docs
            .iter()
            .filter(|d| d.lang == lang)
            .map(|d| {
                let mut o = serde_json::Map::new();
                o.insert("u".into(), d.url.clone().into());
                o.insert("t".into(), d.title.clone().into());
                if !d.description.is_empty() {
                    o.insert("d".into(), d.description.clone().into());
                }
                if !d.headings.is_empty() {
                    o.insert(
                        "h".into(),
                        serde_json::Value::Array(
                            d.headings
                                .iter()
                                .map(|(i, t)| serde_json::json!([i, t]))
                                .collect(),
                        ),
                    );
                }
                o.insert("x".into(), d.text.clone().into());
                if !d.alt.is_empty() {
                    o.insert("a".into(), d.alt.clone().into());
                }
                if let Some(c) = &d.collection {
                    o.insert("c".into(), c.clone().into());
                }
                if !d.fields.is_empty() {
                    let f: serde_json::Map<String, serde_json::Value> = d
                        .fields
                        .iter()
                        .map(|(k, v)| (k.clone(), serde_json::json!(v)))
                        .collect();
                    o.insert("f".into(), serde_json::Value::Object(f));
                }
                serde_json::Value::Object(o)
            })
            .collect();
        let name = lang
            .to_ascii_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect::<String>();
        let name = if name.is_empty() { "x".into() } else { name };
        let body = serde_json::json!({ "cols": cols, "pages": pages });
        files.push(OutputFile {
            path: format!("assets/search-{name}.json"),
            bytes: serde_json::to_vec(&body).unwrap_or_default(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_lue_sans_en_tete_ni_pied() {
        let html = r#"<!doctype html><html lang="fr"><head><title>Déploiement — Docs</title>
<meta property="og:title" content="Déploiement"><meta name="description" content="Publier &amp; héberger."></head>
<body><header><nav>Accueil Guide</nav></header><main><h1>Déploiement</h1>
<div data-revel-search="site"><input placeholder="Chercher"></div>
<h2 id="etapes">Les <em>étapes</em></h2><p>Suivez ces étapes&nbsp;: <b>npm</b> install.</p>
<img src="a.png" alt="Schéma du flux"><script>var x = "<p>non</p>";</script>
<div data-revel-search-skip>Pas ceci</div><h3>Sans ancre</h3></main><footer>Pied</footer></body></html>"#;
        let d = extract(html, "/docs/deploy/").unwrap();
        assert_eq!(d.lang, "fr");
        assert_eq!(d.title, "Déploiement");
        assert_eq!(d.description, "Publier & héberger.");
        assert_eq!(
            d.headings,
            vec![("etapes".to_string(), "Les étapes".to_string())]
        );
        assert!(
            d.text.contains("Suivez ces étapes : npm install."),
            "{}",
            d.text
        );
        for absent in ["Accueil", "Pied", "Chercher", "non", "Pas ceci"] {
            assert!(!d.text.contains(absent), "{absent} : {}", d.text);
        }
        assert_eq!(d.alt, "Schéma du flux");
        let noindex =
            r#"<html><head><meta name="robots" content="noindex"></head><body>x</body></html>"#;
        assert!(extract(noindex, "/x/").is_none());
    }

    #[test]
    fn index_par_langue() {
        let site = Site::new("Essai", "en");
        let docs = vec![
            Doc {
                lang: "en".into(),
                url: "/a/".into(),
                title: "A".into(),
                text: "alpha".into(),
                collection: Some("docs".into()),
                fields: vec![("section".into(), vec!["guides".into()])],
                ..Default::default()
            },
            Doc {
                lang: "fr".into(),
                url: "/fr/a/".into(),
                title: "A".into(),
                ..Default::default()
            },
        ];
        let mut files = Vec::new();
        index_files(&site, &docs, &mut files);
        let names: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            names,
            vec!["assets/search-en.json", "assets/search-fr.json"]
        );
        let v: serde_json::Value = serde_json::from_slice(&files[0].bytes).unwrap();
        assert_eq!(v["pages"][0]["c"], "docs");
        assert_eq!(v["pages"][0]["f"]["section"][0], "guides");
    }
}
