//! Icône du site lisible par Google, versions claire et sombre gardées (D-241).
//!
//! Google ne retient qu'une icône par site, carrée : SVG de rapport 1:1, ou image de 48 px ou d'un
//! multiple de 48. Firefox ignore l'attribut `media` des liens d'icône et prend le dernier lien ;
//! Chrome le respecte. Quand l'icône du site est un SVG qui n'est pas carré, ou qu'elle a une
//! variante sombre en SVG, Revel écrit `/assets/favicon.svg` : un SVG carré qui contient les deux
//! versions, centrées, et passe de l'une à l'autre par `@media (prefers-color-scheme: dark)` à
//! l'intérieur du fichier (méthode qui marche dans Chrome comme dans Firefox). Les fichiers du
//! site ne sont pas modifiés.

use crate::AssetHooks;
use revel_model::Site;
use std::sync::LazyLock;

/// Chemin publié de l'icône produite (adresse stable : Google la garde en mémoire).
pub const PATH: &str = "assets/favicon.svg";

/// Côté du carré de l'icône produite (unités du `viewBox`).
const SIDE: u32 = 100;

static ATTR: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r#"([A-Za-z_:][-A-Za-z0-9_:.]*)\s*=\s*("[^"]*"|'[^']*')"#).expect("motif")
});
static CLASS_SEL: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"\.(-?[_A-Za-z][-_A-Za-z0-9]*)").expect("motif"));

/// Élément racine d'un SVG : attributs (nom, valeur), contenu, taille du `viewBox`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Root {
    attrs: Vec<(String, String)>,
    inner: String,
    view_box: [f64; 4],
}

impl Root {
    /// Carré à 1 % près.
    pub(crate) fn is_square(&self) -> bool {
        let [_, _, w, h] = self.view_box;
        (w - h).abs() <= w.max(h) * 0.01
    }
}

/// Lit l'élément racine `<svg>` (`None` : pas un SVG lisible, ou taille inconnue).
pub(crate) fn parse(svg: &str) -> Option<Root> {
    let mut rest = svg;
    // Déclaration XML, commentaires et DOCTYPE avant la racine.
    let start = loop {
        let i = rest.find('<')?;
        let after = &rest[i..];
        if let Some(c) = after.strip_prefix("<!--") {
            rest = &c[c.find("-->")? + 3..];
        } else if after.starts_with("<?") || after.starts_with("<!") {
            rest = &after[after.find('>')? + 1..];
        } else {
            break i;
        }
    };
    let tag = &rest[start..];
    if !tag.get(..4).is_some_and(|t| t.eq_ignore_ascii_case("<svg"))
        || !tag[4..].starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/')
    {
        return None;
    }
    // Fin de la balise ouvrante, hors guillemets.
    let mut quote = None;
    let mut end = None;
    for (j, c) in tag.char_indices().skip(4) {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => {
                end = Some(j);
                break;
            }
            _ => {}
        }
    }
    let end = end?;
    let head = &tag[4..end];
    let self_closing = head.trim_end().ends_with('/');
    let attrs: Vec<(String, String)> = ATTR
        .captures_iter(head)
        .map(|c| {
            let v = &c[2];
            (c[1].to_string(), v[1..v.len() - 1].to_string())
        })
        .collect();
    let inner = if self_closing {
        String::new()
    } else {
        let body = &tag[end + 1..];
        let close = body.to_ascii_lowercase().rfind("</svg")?;
        body[..close].to_string()
    };
    let get = |n: &str| {
        attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(n))
            .map(|(_, v)| v.as_str())
    };
    let number = |v: &str| -> Option<f64> {
        let v = v.trim();
        let v = v.strip_suffix("px").unwrap_or(v);
        v.parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0)
    };
    let view_box = match get("viewBox") {
        Some(vb) => {
            let n: Vec<f64> = vb
                .split([' ', ',', '\t', '\n', '\r'])
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse::<f64>().ok())
                .collect();
            match n[..] {
                [x, y, w, h] if w > 0.0 && h > 0.0 => [x, y, w, h],
                _ => return None,
            }
        }
        None => [0.0, 0.0, number(get("width")?)?, number(get("height")?)?],
    };
    Some(Root {
        attrs,
        inner,
        view_box,
    })
}

/// SVG carré (`None` : pas un SVG lisible ou taille inconnue) ; sert aux contrôles avant
/// publication.
pub fn svg_is_square(svg: &str) -> Option<bool> {
    parse(svg).map(|r| r.is_square())
}

/// Fichier de `src` lu par les médias du site, s'il s'agit d'un SVG.
fn read_svg(hooks: &dyn AssetHooks, src: &str) -> Option<Root> {
    let path = src.split(['?', '#']).next().unwrap_or(src);
    if !path.to_ascii_lowercase().ends_with(".svg") {
        return None;
    }
    let bytes = hooks.read_media(src)?;
    parse(&String::from_utf8_lossy(&bytes))
}

fn opt(v: &Option<String>) -> Option<&str> {
    v.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

/// SVG `/assets/favicon.svg` à écrire pour ce site, ou `None` : icônes du site servies telles
/// quelles (pas de SVG, déjà carré sans variante sombre, fichier illisible, ou variante sombre
/// qui n'est pas un SVG).
pub(crate) fn adaptive(site: &Site, hooks: &dyn AssetHooks) -> Option<String> {
    let cfg = &site.settings.seo;
    let light = read_svg(hooks, opt(&cfg.favicon)?)?;
    let dark = match opt(&cfg.favicon_dark) {
        Some(d) => Some(read_svg(hooks, d)?),
        None => None,
    };
    if dark.is_none() && light.is_square() {
        return None;
    }
    Some(compose(&light, dark.as_ref()))
}

/// Noms donnés par `attr` (`id`, ou chaque mot de `class`) dans un contenu SVG.
fn names(inner: &str, attr: &str) -> Vec<String> {
    let mut v = Vec::new();
    for c in ATTR.captures_iter(inner) {
        if c[1].eq_ignore_ascii_case(attr) {
            let val = &c[2];
            v.extend(val[1..val.len() - 1].split_whitespace().map(str::to_string));
        }
    }
    v.sort();
    v.dedup();
    v
}

/// Identifiants et classes du contenu préfixés (`l-`, `d-`) : les deux versions vivent dans le
/// même document, leurs dégradés, masques et règles de style ne doivent pas se mélanger.
fn scoped(inner: &str, prefix: &str, root_classes: &[String]) -> String {
    let ids = names(inner, "id");
    let mut classes = names(inner, "class");
    classes.extend(root_classes.iter().cloned());
    let mut out = ATTR
        .replace_all(inner, |c: &regex::Captures| {
            let name = &c[1];
            let raw = &c[2];
            let q = &raw[..1];
            let val = &raw[1..raw.len() - 1];
            let lname = name.to_ascii_lowercase();
            let new = if lname == "id" && ids.iter().any(|i| i == val) {
                format!("{prefix}{val}")
            } else if lname == "class" {
                val.split_whitespace()
                    .map(|w| format!("{prefix}{w}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            } else if (lname == "href" || lname == "xlink:href")
                && let Some(id) = val.strip_prefix('#')
                && ids.iter().any(|i| i == id)
            {
                format!("#{prefix}{id}")
            } else {
                val.to_string()
            };
            format!("{name}={q}{new}{q}")
        })
        .into_owned();
    // Références `url(#id)` (attributs et styles), sélecteurs `#id` et `.classe` des styles.
    for id in &ids {
        for (from, to) in [
            (format!("url(#{id})"), format!("url(#{prefix}{id})")),
            (format!("url('#{id}')"), format!("url('#{prefix}{id}')")),
            (format!("url(\"#{id}\")"), format!("url(\"#{prefix}{id}\")")),
        ] {
            out = out.replace(&from, &to);
        }
    }
    if out.to_ascii_lowercase().contains("<style") {
        out = scope_styles(&out, prefix, &ids, &classes);
    }
    out
}

/// Sélecteurs des blocs `<style>` : `#id` et `.classe` connus du contenu préfixés.
fn scope_styles(svg: &str, prefix: &str, ids: &[String], classes: &[String]) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    loop {
        let lower = rest.to_ascii_lowercase();
        let Some(open) = lower.find("<style") else {
            out.push_str(rest);
            return out;
        };
        let Some(gt) = lower[open..].find('>').map(|g| open + g + 1) else {
            out.push_str(rest);
            return out;
        };
        let close = lower[gt..]
            .find("</style")
            .map(|c| gt + c)
            .unwrap_or(rest.len());
        out.push_str(&rest[..gt]);
        let css = CLASS_SEL.replace_all(&rest[gt..close], |c: &regex::Captures| {
            if classes.iter().any(|k| k == &c[1]) {
                format!(".{prefix}{}", &c[1])
            } else {
                c[0].to_string()
            }
        });
        let mut css = css.into_owned();
        for id in ids {
            css = replace_id_selector(&css, id, prefix);
        }
        out.push_str(&css);
        rest = &rest[close..];
    }
}

/// `#id` suivi d'un caractère qui ne prolonge pas le nom.
fn replace_id_selector(css: &str, id: &str, prefix: &str) -> String {
    let needle = format!("#{id}");
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find(&needle) {
        let after = &rest[i + needle.len()..];
        let ends = after
            .chars()
            .next()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        out.push_str(&rest[..i]);
        if ends {
            out.push_str(&format!("#{prefix}{id}"));
        } else {
            out.push_str(&needle);
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Attributs de la racine d'origine gardés sur sa copie (présentation : `fill`, `stroke`,
/// `style`…) ; taille, position et espaces de noms sont réglés par l'icône produite.
fn kept_attrs(r: &Root) -> String {
    let mut s = String::new();
    for (k, v) in &r.attrs {
        let l = k.to_ascii_lowercase();
        if matches!(
            l.as_str(),
            "xmlns" | "width" | "height" | "x" | "y" | "viewbox" | "class" | "id" | "version"
        ) || l.starts_with("xmlns:")
        {
            continue;
        }
        s.push_str(&format!(" {k}=\"{}\"", v.replace('"', "&quot;")));
    }
    s
}

/// Version placée dans le carré, centrée (`preserveAspectRatio` d'origine, sinon centrée).
fn layer(r: &Root, class: &str, prefix: &str) -> String {
    let [x, y, w, h] = r.view_box;
    let fmt = |n: f64| {
        let s = format!("{n:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    let own: Vec<String> = r
        .attrs
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("class"))
        .map(|(_, v)| v.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default();
    let classes = std::iter::once(class.to_string())
        .chain(own.iter().map(|c| format!("{prefix}{c}")))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "<svg class=\"{}\" width=\"{SIDE}\" height=\"{SIDE}\" viewBox=\"{} {} {} {}\"{}>{}</svg>",
        classes,
        fmt(x),
        fmt(y),
        fmt(w),
        fmt(h),
        kept_attrs(r),
        scoped(&r.inner, prefix, &own)
    )
}

/// Icône carrée : la version claire seule, ou les deux versions et la règle qui les alterne.
pub(crate) fn compose(light: &Root, dark: Option<&Root>) -> String {
    // Espaces de noms des racines (xlink…) repris sur l'icône.
    let mut ns: Vec<(String, String)> = Vec::new();
    for r in std::iter::once(light).chain(dark) {
        for (k, v) in &r.attrs {
            if k.to_ascii_lowercase().starts_with("xmlns:") && !ns.iter().any(|(n, _)| n == k) {
                ns.push((k.clone(), v.clone()));
            }
        }
    }
    let ns: String = ns
        .iter()
        .map(|(k, v)| format!(" {k}=\"{}\"", v.replace('"', "&quot;")))
        .collect();
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\"{ns} viewBox=\"0 0 {SIDE} {SIDE}\" width=\"{SIDE}\" height=\"{SIDE}\">"
    );
    match dark {
        Some(d) => {
            s.push_str(
                "<style>.revel-d{display:none}@media (prefers-color-scheme:dark){.revel-l{display:none}.revel-d{display:inline}}</style>",
            );
            s.push_str(&layer(light, "revel-l", "l-"));
            s.push_str(&layer(d, "revel-d", "d-"));
        }
        None => s.push_str(&layer(light, "revel-l", "l-")),
    }
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONO: &str = r#"<?xml version="1.0"?><!-- logo --><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 281.2 219.5" fill="currentColor"><path d="M0 0h10v10z"/></svg>"#;

    #[test]
    fn racine_lue() {
        let r = parse(MONO).unwrap();
        assert_eq!(r.view_box, [0.0, 0.0, 281.2, 219.5]);
        assert!(!r.is_square());
        assert_eq!(r.inner, r#"<path d="M0 0h10v10z"/>"#);
        let sq = parse(r#"<svg width="48px" height="48"><g/></svg>"#).unwrap();
        assert!(sq.is_square());
        assert!(parse("<html></html>").is_none());
        assert!(parse(r#"<svg viewBox="0 0 0 10"></svg>"#).is_none());
        assert!(parse(r#"<svg width="100%"></svg>"#).is_none());
        assert!(parse(r#"<svgx viewBox="0 0 1 1"></svgx>"#).is_none());
    }

    #[test]
    fn icone_carree_claire_et_sombre() {
        let l = parse(MONO).unwrap();
        let d = parse(&MONO.replace("currentColor", "#fff")).unwrap();
        let s = compose(&l, Some(&d));
        let root = parse(&s).unwrap();
        assert!(root.is_square(), "{s}");
        assert!(s.contains("@media (prefers-color-scheme:dark)"));
        assert!(s.contains(r#"<svg class="revel-l" width="100" height="100" viewBox="0 0 281.2 219.5" fill="currentColor">"#), "{s}");
        assert!(s.contains(r##"<svg class="revel-d" width="100" height="100" viewBox="0 0 281.2 219.5" fill="#fff">"##), "{s}");
        // Version claire seule : pas de règle de thème.
        let one = compose(&l, None);
        assert!(!one.contains("<style"));
        assert!(parse(&one).unwrap().is_square());
    }

    #[test]
    fn identifiants_et_classes_separes() {
        let src = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 20 10" class="logo"><defs><linearGradient id="g"/><style>.a{fill:url(#g)} #g2{opacity:.5} .b{color:#abc} .logo{stroke:red}</style></defs><rect id="g2" class="a b" fill="url(#g)"/><use xlink:href="#g"/><use href="#ailleurs"/></svg>"##;
        let r = parse(src).unwrap();
        let s = compose(&r, Some(&r));
        assert!(
            s.contains(r#"xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 100 100""#),
            "{s}"
        );
        for p in ["l-", "d-"] {
            assert!(s.contains(&format!(r#"id="{p}g""#)), "{s}");
            assert!(s.contains(&format!(r#"class="{p}a {p}b""#)), "{s}");
            assert!(s.contains(&format!("url(#{p}g)")), "{s}");
            assert!(s.contains(&format!(r##"xlink:href="#{p}g""##)), "{s}");
            assert!(s.contains(&format!(".{p}a{{")), "{s}");
            assert!(s.contains(&format!("#{p}g2{{")), "{s}");
        }
        assert!(
            s.contains("revel-l l-logo") && s.contains("revel-d d-logo"),
            "{s}"
        );
        assert!(
            s.contains(".l-logo{stroke:red}") && s.contains(".d-logo{stroke:red}"),
            "{s}"
        );
        // Couleur et référence extérieure inchangées.
        assert!(s.contains("color:#abc"), "{s}");
        assert!(s.contains(r##"href="#ailleurs""##), "{s}");
    }
}
