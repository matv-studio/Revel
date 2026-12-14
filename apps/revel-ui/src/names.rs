//! Noms simples des éléments (calques, fil d'Ariane, étiquettes du canevas) : la classe principale
//! rendue lisible (`hero__media` -> « Hero media »), sinon la nature de l'élément dans la langue de
//! l'interface (« Titre 1 », « Paragraphe », « Bloc »…). La balise et les classes restent en
//! info-bulle.

use crate::{Ui, icons};
use leptos::prelude::*;

/// Balises et clé de leur nom (sans la balise des titres, traitée à part).
const TAGS: &[(&str, &str)] = &[
    ("section", "el-section"),
    ("div", "el-div"),
    ("p", "el-p"),
    ("a", "el-a"),
    ("button", "el-button"),
    ("img", "el-img"),
    ("picture", "el-img"),
    ("svg", "el-svg"),
    ("video", "el-video"),
    ("audio", "el-audio"),
    ("iframe", "el-iframe"),
    ("ul", "el-ul"),
    ("ol", "el-ol"),
    ("li", "el-li"),
    ("nav", "el-nav"),
    ("header", "el-header"),
    ("footer", "el-footer"),
    ("main", "el-main"),
    ("article", "el-article"),
    ("aside", "el-aside"),
    ("form", "el-form"),
    ("input", "el-input"),
    ("textarea", "el-textarea"),
    ("select", "el-select"),
    ("label", "el-label"),
    ("span", "el-span"),
    ("strong", "el-strong"),
    ("b", "el-strong"),
    ("em", "el-em"),
    ("i", "el-em"),
    ("blockquote", "el-blockquote"),
    ("figure", "el-figure"),
    ("figcaption", "el-figcaption"),
    ("table", "el-table"),
    ("hr", "el-hr"),
    ("body", "el-body"),
    ("code", "el-code"),
    ("pre", "el-code"),
    ("small", "el-small"),
    ("time", "el-time"),
    ("address", "el-address"),
    ("details", "el-details"),
    ("summary", "el-summary"),
    ("dialog", "el-dialog"),
];

/// Niveau d'un titre (`h1` -> 1).
fn heading(tag: &str) -> Option<u8> {
    let b = tag.as_bytes();
    (b.len() == 2 && b[0].eq_ignore_ascii_case(&b'h') && (b'1'..=b'6').contains(&b[1]))
        .then(|| b[1] - b'0')
}

/// Classe principale : la dernière qui prolonge la première (`bloc bloc-hero` -> `bloc-hero`,
/// `btn btn--primary` -> `btn--primary`), sinon la première (`lien is-active` -> `lien`).
pub fn main_class(classes: &str) -> Option<&str> {
    let first = classes.split_whitespace().next()?;
    Some(
        classes
            .split_whitespace()
            .rfind(|c| c.starts_with(first))
            .unwrap_or(first),
    )
}

/// `hero__media` -> « Hero media ».
/// Nom d'une icône dans la langue de l'interface : icône intégrée de Revel traduite (« croix » →
/// « Close »), sinon nom tiré du fichier (icônes importées, bibliothèques en ligne).
pub fn icon_label(ui: Ui, name: &str) -> String {
    if revel_edit::icons::icon(name).is_some() {
        return ui.tx(&format!("icon-{name}"), &[]);
    }
    humanize(name)
}

/// Une icône intégrée répond-elle à la recherche ? Son nom dans la langue de l'interface, en
/// anglais, ou son identifiant ; chaque mot cherché doit s'y trouver (sans accents ni casse).
pub fn icon_matches(ui: Ui, name: &str, query: &str) -> bool {
    let fold = |t: &str| -> String {
        t.to_lowercase()
            .chars()
            .map(|c| match c {
                'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'î' | 'ï' | 'í' => 'i',
                'ô' | 'ö' | 'ó' | 'õ' => 'o',
                'ù' | 'û' | 'ü' | 'ú' => 'u',
                'ç' => 'c',
                'ñ' => 'n',
                'œ' => 'o',
                c => c,
            })
            .collect()
    };
    let hay = fold(&format!(
        "{} {} {}",
        icon_label(ui, name),
        crate::tr("en", &format!("icon-{name}"), &[]),
        name.replace('-', " ")
    ));
    fold(query).split_whitespace().all(|t| hay.contains(t))
}

pub fn humanize(class: &str) -> String {
    let words: Vec<&str> = class.split(['-', '_']).filter(|w| !w.is_empty()).collect();
    let s = words.join(" ");
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Nom affiché d'un composant : son nom, sinon la fin de son identifiant rendue lisible
/// (`partials/card-project` -> « Card project »).
pub fn component_name(c: &revel_model::Component) -> String {
    c.name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| humanize(c.id.rsplit('/').next().unwrap_or(&c.id)))
}

/// Nature de l'élément (« Titre 1 », « Paragraphe »…), réactive.
pub fn type_name(ui: Ui, tag: &str) -> String {
    let tag = tag.to_ascii_lowercase();
    if let Some(level) = heading(&tag) {
        return ui.tx("el-heading", &[("level", level.to_string())]);
    }
    match TAGS.iter().find(|(t, _)| *t == tag) {
        Some((_, k)) => ui.tx(k, &[]),
        None => ui.tx("el-other", &[]),
    }
}

/// Classes des éléments du panneau « Ajouter » : leur nom est celui de la tuile, dans la langue
/// de l'interface (« Accordéon », « Ticker ») plutôt que la classe rendue lisible.
const PRESET_NAMES: &[(&str, &str)] = &[
    ("accordeon", "insert-accordion"),
    ("barre-nav", "insert-navbar"),
    ("barre-progression", "insert-progress"),
    ("bloc-appel", "insert-block-cta"),
    ("bloc-avantages", "insert-block-features"),
    ("bloc-contact", "insert-block-contact"),
    ("bloc-faq", "insert-block-faq"),
    ("bloc-formulaire", "insert-form"),
    ("bloc-hero", "insert-block-hero"),
    ("bloc-temoignage", "insert-block-testimonial"),
    ("bloc-texte-image", "insert-block-text-image"),
    ("carrousel", "insert-carousel"),
    ("colonnes", "insert-columns"),
    ("consentement", "insert-consent"),
    ("defilement", "insert-ticker"),
    ("diaporama", "insert-slideshow"),
    ("filtres", "insert-filters"),
    ("grille", "insert-grid"),
    ("icone", "insert-icon"),
    ("interrupteur", "insert-switch"),
    ("langues", "insert-locale-switch"),
    ("lecteur", "insert-video-player"),
    ("liste-collection", "insert-collection-list"),
    ("lottie", "insert-lottie"),
    ("media-survol", "insert-hover-media"),
    ("onglets", "insert-tabs"),
    ("revele", "insert-reveal"),
    ("sommaire", "insert-toc"),
    ("texte-riche", "insert-rich-text"),
];

/// Nom des éléments ajoutés sans classe, d'après leur nature (`data-revel-base`, D-159).
const BASE_NAMES: &[(&str, &str)] = &[
    ("grid", "insert-grid"),
    ("columns", "insert-columns"),
    ("button", "insert-button"),
    ("video", "insert-video"),
    ("pixels", "insert-pixels"),
    ("cart-add", "insert-cart-add"),
    ("cart-badge", "insert-cart-badge"),
    ("hover-media", "insert-hover-media"),
    ("lottie", "insert-lottie"),
    ("collection", "insert-collection-list"),
    ("reveal", "insert-reveal"),
    ("progress", "insert-progress"),
    ("tabs", "insert-tabs"),
    ("accordion", "insert-accordion"),
    ("accordion-group", "insert-accordion"),
    ("clock", "insert-clock"),
    ("embed", "insert-embed"),
    ("toc", "insert-toc"),
    ("switch", "insert-switch"),
    ("consent", "insert-consent"),
    ("filters", "insert-filters"),
    ("video-player", "insert-video-player"),
    ("ticker", "insert-ticker"),
    ("carousel", "insert-carousel"),
    ("slideshow", "insert-slideshow"),
    ("navbar", "insert-navbar"),
    ("locales", "insert-locale-switch"),
    ("model", "insert-model"),
    ("mview", "insert-model"),
    ("cms-field", "insert-cms-field"),
    ("prevnext", "insert-prevnext"),
    ("hscroll", "insert-hscroll"),
    ("tabs-panel", "tabs-panel"),
    ("tabs-bar", "tabs-bar"),
    ("dragzone", "insert-dragzone"),
    // Recherche (D-237) et ses parties, calques ordinaires.
    ("search", "insert-search-tool"),
    ("search-open", "search-part-open"),
    ("search-panel", "search-part-panel"),
    ("search-field", "search-part-field"),
    ("search-input", "search-part-input"),
    ("search-key", "search-part-key"),
    ("search-count", "search-part-count"),
    ("search-prev", "search-part-prev"),
    ("search-next", "search-part-next"),
    ("search-results", "search-part-results"),
    ("search-group", "search-part-group"),
    ("search-result", "search-part-result"),
    ("search-result-title", "search-part-result-title"),
    ("search-result-excerpt", "search-part-result-excerpt"),
    ("search-section", "search-part-section"),
    ("search-empty", "search-part-empty"),
    // Texte dans une ligne (D-217) : « Text », comme un paragraphe ; posé par les calques.
    ("text-span", "el-p"),
];

/// Parties de la recherche (`data-revel-part`), nommées dans les calques.
const SEARCH_PARTS: &[&str] = &[
    "open",
    "panel",
    "field",
    "input",
    "key",
    "count",
    "prev",
    "next",
    "results",
    "group",
    "result",
    "result-title",
    "result-excerpt",
    "section",
    "empty",
];

/// Classes d'un élément pour son nom : sans classe, sa nature (`@switch`) s'il en a une.
pub fn with_base(class: String, attrs: &[revel_model::Attr]) -> String {
    // Outil reconnu à son réglage (D-217) : nommé comme l'outil, même avec une classe.
    if !attrs.iter().any(|a| a.name == revel_model::BASE_ATTR)
        && let Some(k) = revel_model::tool_of(attrs)
    {
        return format!("@{k}");
    }
    if !class.trim().is_empty() {
        return class;
    }
    // Partie de la recherche (D-237) : nommée par son rôle (champ, résultat…).
    if let Some(p) = attrs
        .iter()
        .find(|a| a.name == revel_model::PART_ATTR)
        .and_then(|a| a.value.as_deref())
        .filter(|p| SEARCH_PARTS.contains(p))
    {
        return format!("@search-{p}");
    }
    attrs
        .iter()
        .find(|a| a.name == revel_model::BASE_ATTR)
        .and_then(|a| a.value.as_deref())
        .map(|k| format!("@{k}"))
        .unwrap_or(class)
}

/// Nom de l'outil « Previous / Next » (D-218) d'après le sens de sa boucle : « Next item » ou
/// « Previous item » (calques, en-tête de Styles).
pub fn prev_next_name(ui: Ui, n: &revel_model::Node) -> Option<String> {
    let revel_model::Node::Element {
        attrs, children, ..
    } = n
    else {
        return None;
    };
    if !attrs
        .iter()
        .any(|a| a.name == revel_model::BASE_ATTR && a.value.as_deref() == Some("prevnext"))
    {
        return None;
    }
    let next = children.iter().find_map(|c| match c {
        revel_model::Node::Each { expr, .. } => {
            revel_edit::collection::Query::parse(expr).and_then(|q| q.neighbor)
        }
        _ => None,
    })?;
    Some(ui.tx(
        if next.next {
            "prevnext-next-item"
        } else {
            "prevnext-prev-item"
        },
        &[],
    ))
}

/// Nom affiché d'un élément : classe principale rendue lisible, sinon sa nature.
pub fn element_name(ui: Ui, tag: &str, classes: &str) -> String {
    if let Some(kind) = classes.trim().strip_prefix('@')
        && let Some((_, key)) = BASE_NAMES.iter().find(|(k, _)| *k == kind)
    {
        return ui.tx(key, &[]);
    }
    let main = main_class(classes);
    if let Some((_, key)) = main.and_then(|m| PRESET_NAMES.iter().find(|(c, _)| *c == m)) {
        return ui.tx(key, &[]);
    }
    // Sans les classes (D-207) : nom d'après le rôle, jamais d'après une classe.
    if !ui.settings.with(|s| s.classes) {
        let tag = tag.to_ascii_lowercase();
        let buttonish = classes.split_whitespace().any(|c| {
            ["btn", "button", "bouton", "cta"].iter().any(|w| {
                c == *w
                    || c.starts_with(&format!("{w}-"))
                    || c.starts_with(&format!("{w}_"))
                    || c.ends_with(&format!("-{w}"))
                    || c.ends_with(&format!("__{w}"))
            })
        });
        if matches!(tag.as_str(), "a" | "button") && buttonish {
            return ui.tx("el-button", &[]);
        }
        return type_name(ui, &tag);
    }
    main.map(humanize)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| type_name(ui, tag))
}

/// Nom technique (`h1.bloc-titre.grand`), pour les info-bulles.
pub fn technical(tag: &str, classes: &str) -> String {
    let mut s = tag.to_ascii_lowercase();
    for c in classes.split_whitespace().filter(|c| !c.starts_with('@')) {
        s.push('.');
        s.push_str(c);
    }
    s
}

/// Info-bulle d'un élément : nature et nom technique.
pub fn tooltip(ui: Ui, tag: &str, classes: &str) -> String {
    format!("{} · {}", type_name(ui, tag), technical(tag, classes))
}

/// Icône selon la nature de l'élément.
pub fn icon(tag: &str) -> AnyView {
    let tag = tag.to_ascii_lowercase();
    if heading(&tag).is_some() {
        return icons::heading();
    }
    match tag.as_str() {
        "p" | "blockquote" | "figcaption" | "address" | "pre" | "code" => icons::text_left(),
        "span" | "strong" | "b" | "em" | "i" | "small" | "label" | "time" | "summary" => {
            icons::text()
        }
        "a" => icons::link(),
        "button" => icons::button(),
        "img" | "picture" | "figure" | "svg" => icons::image(),
        "video" | "iframe" => icons::video(),
        "audio" => icons::audio(),
        "ul" | "li" => icons::list(),
        "ol" => icons::list_ordered(),
        "form" | "input" | "textarea" | "select" => icons::field(),
        "nav" => icons::menu(),
        "section" | "header" | "footer" | "main" | "article" | "aside" => icons::section(),
        "body" => icons::page(),
        _ => icons::box_(),
    }
}

/// Noms des natures pour le canevas (étiquettes de sélection et de glisser) : balise -> nom.
pub fn canvas_labels(ui: Ui) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for (t, k) in TAGS {
        map.insert((*t).to_string(), ui.now(k, &[]).into());
    }
    for level in 1..=6u8 {
        map.insert(
            format!("h{level}"),
            ui.now("el-heading", &[("level", level.to_string())]).into(),
        );
    }
    // Outil « Champ CMS » (D-196) : nommé par sa marque, pas par sa balise.
    map.insert(
        "@cms-field".to_string(),
        ui.now("insert-cms-field", &[]).into(),
    );
    // Recherche (D-237) : nommée par sa marque.
    map.insert(
        "@search".to_string(),
        ui.now("insert-search-tool", &[]).into(),
    );
    serde_json::json!({
        "type": "labels",
        "tags": map,
        "other": ui.now("el-other", &[]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classe_principale_et_nom_lisible() {
        assert_eq!(main_class("bloc bloc-hero"), Some("bloc-hero"));
        assert_eq!(main_class("btn btn--primary"), Some("btn--primary"));
        assert_eq!(main_class("lien is-active"), Some("lien"));
        assert_eq!(main_class("  "), None);
        assert_eq!(humanize("hero__media"), "Hero media");
        assert_eq!(humanize("btn--primary"), "Btn primary");
        assert_eq!(humanize("éclat"), "Éclat");
        assert_eq!(humanize("--"), "");
        assert_eq!(heading("H2"), Some(2));
        assert_eq!(heading("h7"), None);
        assert_eq!(heading("hr"), None);
        assert_eq!(technical("H1", "a  b"), "h1.a.b");
    }
}

/// Icône d'un outil fermé d'après sa nature (`data-revel-base`), montrée sur sa ligne des calques
/// (D-174).
pub fn tool_icon(base: &str) -> Option<AnyView> {
    Some(match base {
        "carousel" | "slideshow" => icons::carousel(),
        "tabs" => icons::tabs(),
        "accordion" | "accordion-group" => icons::accordion(),
        "navbar" => icons::navbar(),
        "filters" => icons::filter(),
        "toc" => icons::list(),
        "video-player" => icons::play(),
        "ticker" => icons::ticker(),
        "switch" => icons::toggle(),
        "consent" => icons::check(),
        "progress" => icons::progress(),
        "locales" => icons::globe(),
        "model" | "mview" => icons::cube(),
        "reveal" => icons::eye(),
        "clock" => icons::clock(),
        "cms-field" => icons::database(),
        "prevnext" => icons::prevnext(),
        "hscroll" => icons::hscroll(),
        "dragzone" => icons::dragzone(),
        "search" => icons::search(),
        _ => return None,
    })
}
