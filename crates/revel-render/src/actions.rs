//! Interactions entre éléments (6.3) : éléments `data-revel-on` (déclencheur, action, élément
//! visé ; voir `revel_edit::actions`) et onglets `data-revel-tabs`. Les pages qui en contiennent
//! reçoivent `/assets/revel-actions.js`, produit une fois pour le site ; pas dans le canevas de
//! l'éditeur (un clic y sélectionne), mais dans l'aperçu.

use crate::OutputFile;

/// Adresse du script dans le site.
pub const URL: &str = "/assets/revel-actions.js";

/// Script (source commentée).
const SOURCE: &str = include_str!("actions.js");

/// Lecteur aux commandes de Revel (D-230, D-231) : fonctions partagées avec l'aperçu du canevas.
pub const PLAYER: &str = include_str!("player.js");

/// Marque de la place du lecteur dans `actions.js` (ligne à elle seule).
const PLAYER_MARK: &str = "/*@player*/";

/// Script complet (source commentée) : le lecteur à sa place.
fn source() -> String {
    with_player(SOURCE, PLAYER)
}

/// `source` avec la ligne de la marque remplacée par `player`, quelle que soit la fin de ligne :
/// un dépôt extrait sous Windows avec conversion des fins de ligne donne `\r\n`, et une
/// recherche de `"  /*@player*/\n"` y échouait (D-235 : lecteur absent des sites construits par
/// Revel 1.0.4 pour Windows).
fn with_player(source: &str, player: &str) -> String {
    let Some(at) = source.find(PLAYER_MARK) else {
        debug_assert!(false, "marque du lecteur absente de actions.js");
        return source.to_string();
    };
    let start = source[..at].rfind('\n').map_or(0, |i| i + 1);
    let end = source[at..].find('\n').map_or(source.len(), |i| at + i + 1);
    let mut out = String::with_capacity(source.len() + player.len());
    out.push_str(&source[..start]);
    out.push_str(player);
    if !player.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&source[end..]);
    out
}

/// Script sans commentaires ni indentation (le site publié).
pub fn script() -> String {
    strip(&source())
}

/// Source d'un script sans commentaires ni indentation.
pub(crate) fn strip(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut in_block = false;
    for line in source.lines() {
        let t = line.trim();
        if in_block {
            if t.ends_with("*/") {
                in_block = false;
            }
            continue;
        }
        if t.starts_with("/*") {
            in_block = !t.ends_with("*/");
            continue;
        }
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        out.push_str(t);
        out.push('\n');
    }
    out
}

/// La page contient une interaction, des onglets, un carrousel, un diaporama ou un lecteur vidéo.
pub fn uses(html: &str) -> bool {
    html.contains(" data-revel-on=")
        || html.contains(" data-revel-tabs")
        || html.contains(" data-revel-slider")
        || html.contains(" data-revel-video")
        || html.contains(" data-revel-skin=")
        || html.contains(" data-revel-filters")
        || html.contains(" data-revel-toc")
        || html.contains(" data-revel-consent")
        || html.contains(" data-revel-switch")
        || html.contains(" data-revel-hover-media")
        || html.contains(" data-revel-reveal")
        || html.contains(" data-revel-cart")
        || html.contains(" data-revel-drag")
        || html.contains(" data-revel-hscroll")
}

/// Page avec des interactions : script ajouté avant `</head>` (pas dans le canevas). Rend la page
/// et vrai si elle en contient.
pub fn wire(html: String, scripts: bool) -> (String, bool) {
    if !uses(&html) {
        return (html, false);
    }
    if !scripts {
        return (html, true);
    }
    let mut code = format!("<script src=\"{URL}\" defer></script>");
    // Bandeau de consentement : masqué dès l'affichage, ouvert par le script s'il le faut.
    if html.contains(" data-revel-consent=") || html.contains(" data-revel-consent>") {
        code.push_str("<style>[data-revel-consent]:not(.rv-open){display:none}</style>");
    }
    // Surimpressions (D-212) visées par un identifiant ou une classe : cachées dès l'affichage,
    // avant le script (sans JavaScript, la classe `rv-js` manque et elles restent lisibles).
    let hidden = overlay_targets(&html);
    if !hidden.is_empty() {
        let sel = hidden
            .iter()
            .map(|t| format!(".rv-js {t}:not(.rv-ov-open)"))
            .collect::<Vec<_>>()
            .join(",");
        code.push_str(&format!(
            "<script>document.documentElement.classList.add(\"rv-js\")</script><style>{sel}{{display:none}}</style>"
        ));
    }
    (crate::insert_before(&html, "</head>", &code, false), true)
}

/// Éléments ouverts en surimpression visés par un identifiant ou une classe (`#contact`, `.menu`),
/// ou l'élément qui suit le déclencheur (`next`, cible par défaut de l'interface : info-bulle,
/// menu) : `[data-revel-on="…"]+*`, sans quoi il s'affichait le temps que le script arrive.
fn overlay_targets(html: &str) -> Vec<String> {
    let re = regex::Regex::new(r#"\bdata-revel-on="([^"]*)""#).expect("regex");
    let rule = regex::Regex::new(
        r"(?:^|;)\s*\S+\s+overlay(?::\S*)?\s+([#.][A-Za-z0-9_-]+|next)\s*(?:;|$)",
    )
    .expect("regex");
    let mut out: Vec<String> = Vec::new();
    for c in re.captures_iter(html) {
        let v = c[1].to_string();
        // Règles une à une (un `;` les sépare).
        for part in v.split(';') {
            let Some(m) = rule.captures(part.trim()) else {
                continue;
            };
            let sel = if &m[1] == "next" {
                // Valeur de l'attribut telle que le navigateur la lit (entités décodées), puis
                // écrite en chaîne CSS.
                let raw = v
                    .replace("&quot;", "\"")
                    .replace("&#39;", "'")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&");
                let css = raw.replace('\\', "\\\\").replace('"', "\\\"");
                format!("[data-revel-on=\"{css}\"]+*")
            } else {
                m[1].to_string()
            };
            if !out.contains(&sel) {
                out.push(sel);
            }
        }
    }
    out
}

/// Script ajouté au site si une page au moins contient une interaction.
pub fn script_file(used: bool, files: &mut Vec<OutputFile>) {
    if used {
        files.push(OutputFile {
            path: URL.trim_start_matches('/').to_string(),
            bytes: script().into_bytes(),
        });
    }
}

/// Média au survol (`data-revel-hover-media`) : image d'attente (vidéo) ou image (image) du
/// premier élément survolé écrite dans le média, visible sans attendre le script ni sans
/// JavaScript ; le média suit ainsi les contenus de la liste qui le pilote.
pub(crate) fn prefill_hover(html: &str) -> String {
    if !html.contains(" data-revel-hover-media=") {
        return html.to_string();
    }
    let disp_re =
        regex::Regex::new(r#"(?s)<(video|img)\b[^>]*?\sdata-revel-hover-media="([^"]+)"[^>]*>"#)
            .expect("regex");
    let value = |tag: &str, name: &str| -> Option<String> {
        regex::Regex::new(&format!(r#"\s{}="([^"]*)""#, regex::escape(name)))
            .expect("regex")
            .captures(tag)
            .map(|c| c[1].to_string())
    };
    let first_trigger = |name: &str| -> Option<String> {
        let re = regex::Regex::new(&format!(
            r#"(?s)<[a-zA-Z][^>]*\sdata-revel-media-for="{}"[^>]*>"#,
            regex::escape(name)
        ))
        .expect("regex");
        re.find(html).map(|m| m.as_str().to_string())
    };
    disp_re
        .replace_all(html, |c: &regex::Captures| {
            let tag = c[0].to_string();
            let Some(first) = first_trigger(&c[2]) else {
                return tag;
            };
            let (attr, v) = if c[1].eq_ignore_ascii_case("video") {
                ("poster", value(&first, "data-revel-media-poster"))
            } else {
                ("src", value(&first, "data-revel-media"))
            };
            let Some(v) = v.filter(|v| !v.trim().is_empty()) else {
                return tag;
            };
            let current = value(&tag, attr);
            if current.as_deref().is_some_and(|x| !x.trim().is_empty()) {
                return tag;
            }
            let mut out = match current {
                // Attribut vide (`src=""`) : remplacé.
                Some(_) => regex::Regex::new(&format!(r#"\s{attr}="[^"]*""#))
                    .expect("regex")
                    .replace(&tag, "")
                    .into_owned(),
                None => tag,
            };
            let at = if out.ends_with("/>") {
                out.len() - 2
            } else {
                out.len() - 1
            };
            out.insert_str(at, &format!(" {attr}=\"{v}\""));
            out
        })
        .into_owned()
}

#[cfg(test)]
mod tests {

    #[test]
    fn media_au_survol_prerempli() {
        let html = r#"<div><video class="v" muted data-revel-hover-media="h"></video><ol><li><a href="/a/" data-revel-media-for="h" data-revel-media="/a.mp4" data-revel-media-poster="/a.jpg?x=1&amp;y=2">A</a></li><li><a data-revel-media-for="h" data-revel-media="/b.mp4" data-revel-media-poster="/b.jpg">B</a></li></ol><img data-revel-hover-media="i" src=""><p data-revel-media-for="i" data-revel-media="/c.png">C</p></div>"#;
        let out = prefill_hover(html);
        assert!(
            out.contains(
                r#"<video class="v" muted data-revel-hover-media="h" poster="/a.jpg?x=1&amp;y=2">"#
            ),
            "{out}"
        );
        assert!(
            out.contains(r#"<img data-revel-hover-media="i" src="/c.png">"#),
            "{out}"
        );
        assert_eq!(prefill_hover("<p>x</p>"), "<p>x</p>");
        assert!(uses(r#"<video data-revel-hover-media="h">"#));
        assert!(uses(r#"<div class="revele" data-revel-reveal="spot">"#));
    }
    use super::*;

    /// D-235 : le lecteur est dans le script publié, fins de ligne Unix ou Windows.
    #[test]
    fn lecteur_dans_le_script() {
        let s = script();
        assert!(s.contains("function skinOf(box)"));
        assert!(s.contains("function inlineVideo(v)"));
        assert!(!s.contains(PLAYER_MARK));
        let crlf = SOURCE.replace('\n', "\r\n");
        let out = strip(&with_player(&crlf, &PLAYER.replace('\n', "\r\n")));
        assert!(out.contains("function skinOf(box)"));
        assert!(!out.contains(PLAYER_MARK));
        assert_eq!(strip(&with_player(&crlf, PLAYER)), strip(&source()));
    }

    #[test]
    fn page_avec_interactions() {
        let html = "<html><head></head><body><button data-revel-on=\"click class:is-open #menu\">M</button></body></html>";
        let (out, used) = wire(html.to_string(), true);
        assert!(
            used && out
                .contains("<script src=\"/assets/revel-actions.js\" defer></script>\n</head>")
        );
        let (canvas, used) = wire(html.to_string(), false);
        assert!(used && !canvas.contains("revel-actions"));
        let tabs =
            "<html><head></head><body><div class=\"onglets\" data-revel-tabs></div></body></html>";
        assert!(wire(tabs.to_string(), true).1);
        assert!(!wire("<html><head></head><body></body></html>".into(), true).1);
        // Interrupteur des sons : le script est ajouté.
        let sw =
            "<html><head></head><body><button data-revel-switch=\"music\">M</button></body></html>";
        assert!(wire(sw.to_string(), true).1);
        let s = script();
        assert!(s.contains("data-revel-on") && !s.contains("Sans JavaScript, la page"));
        assert!(s.contains("rv-switch:") && s.contains("sound=") && s.contains("music:"));
        // Surimpression : cachée avant le script, sauf sans JavaScript.
        let ov = "<html><head></head><body><button data-revel-on=\"click overlay:center:rise:outside+lock:000000@55 #contact; click close self\">C</button><a data-revel-on=\"hover overlay:next:fade:-:none .aide\">?</a><b data-revel-on=\"click overlay next\">x</b></body></html>";
        let (out, _) = wire(ov.to_string(), true);
        assert!(
            out.contains("classList.add(\"rv-js\")")
                && out.contains(
                    ".rv-js #contact:not(.rv-ov-open),.rv-js .aide:not(.rv-ov-open),.rv-js [data-revel-on=\"click overlay next\"]+*:not(.rv-ov-open){display:none}"
                ),
            "{out}"
        );
        assert_eq!(overlay_targets(html), Vec::<String>::new());
    }
}
