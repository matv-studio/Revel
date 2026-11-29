//! Interrupteur clair / sombre du site (D-149) : un élément `data-revel-switch="theme"` bascule le
//! site entre ses couleurs claires et sombres (réglées dans Paramètres › Couleurs, écrites dans
//! `@media (prefers-color-scheme: dark)`), choix gardé par le navigateur ; sans choix, le site
//! suit le thème de l'appareil. Le script, placé à la fin de `<head>` (après les feuilles de
//! style), réécrit les requêtes `prefers-color-scheme` des feuilles avant le premier affichage :
//! pas de flash du mauvais thème. `html` reçoit `data-revel-scheme="dark|light"` ; l'interrupteur
//! `aria-pressed="true"` et la classe `is-active` en mode sombre, son texte
//! `data-revel-switch-text="Sombre|Clair"`. Thème par défaut du site (D-168, `settings.default_scheme`) :
//! appliqué tant que le visiteur n'a pas choisi, à la place du thème de l'appareil. Thèmes ajoutés
//! (D-207) : `data-revel-theme` posé sur `<html>` ; sélecteur en menu (`data-revel-theme-menu`) ou
//! en boutons (`data-revel-theme-pick`), bouton qui passe d'un thème à l'autre (`data-revel-themes`).

/// Script (source commentée).
const SOURCE: &str = include_str!("theme.js");

/// La page contient un interrupteur ou un sélecteur de thème.
pub fn uses(html: &str) -> bool {
    html.contains("data-revel-switch=\"theme\"")
        || html.contains("data-revel-theme-pick")
        || html.contains("data-revel-theme-menu")
}

/// Texte JSON sûr dans un script (`<` échappé).
fn json(v: &serde_json::Value) -> String {
    v.to_string().replace('<', "\\u003c")
}

/// Page du site : script ajouté juste avant `</head>` (pas dans le canevas : `scripts` faux),
/// quand la page a un sélecteur de thème ou que le site a un thème par défaut. `default` : `dark`,
/// `light` ou un thème ajouté ; `customs` : thèmes ajoutés (identifiant, thème de départ).
pub fn wire(
    html: String,
    scripts: bool,
    default: Option<&str>,
    customs: &[(String, String)],
) -> String {
    let default =
        default.filter(|d| matches!(*d, "dark" | "light") || customs.iter().any(|(id, _)| id == d));
    if !scripts || !(uses(&html) || default.is_some()) {
        return html;
    }
    let map: serde_json::Map<String, serde_json::Value> = customs
        .iter()
        .map(|(id, from)| {
            let f = if from == "dark" { "dark" } else { "light" };
            (id.clone(), serde_json::Value::String(f.into()))
        })
        .collect();
    let script = crate::actions::strip(SOURCE)
        .replacen(
            "D = null",
            &format!(
                "D = {}",
                default.map_or("null".to_string(), |d| json(&serde_json::Value::String(
                    d.into()
                )))
            ),
            1,
        )
        .replacen(
            "T = {}",
            &format!("T = {}", json(&serde_json::Value::Object(map))),
            1,
        );
    crate::insert_before(
        &html,
        "</head>",
        &format!("<script>{script}</script>"),
        false,
    )
}

/// Thèmes ajoutés du site : (identifiant, thème de départ).
pub fn customs(site: &revel_model::Site) -> Vec<(String, String)> {
    site.settings
        .themes
        .iter()
        .filter(|t| t.id != "light" && t.id != "dark")
        .map(|t| (t.id.clone(), t.from.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupteur_clair_sombre() {
        let page = "<html><head><link rel=\"stylesheet\" href=\"/a.css\"></head><body><button data-revel-switch=\"theme\">x</button></body></html>".to_string();
        let out = wire(page.clone(), true, None, &[]);
        let s = out.find("<script>").unwrap();
        assert!(out.find("a.css").unwrap() < s && s < out.find("</head>").unwrap());
        assert!(out.contains("RevelTheme") && out.contains("prefers-color-scheme"));
        assert!(!out.contains("// "), "commentaires retirés");
        assert_eq!(wire(page, false, None, &[]).matches("<script>").count(), 0);
        let plain = "<html><head></head><body></body></html>".to_string();
        assert_eq!(wire(plain.clone(), true, None, &[]), plain);
        // Thème par défaut du site : script présent sans interrupteur, valeur écrite.
        let dark = wire(plain.clone(), true, Some("dark"), &[]);
        assert!(dark.contains("D = \"dark\"") && !dark.contains("D = null"));
        assert_eq!(wire(plain.clone(), true, Some("auto"), &[]), plain);
        // Thème ajouté (D-207) : par défaut, et connu du script avec son mode.
        let rose = [("rose".to_string(), "light".to_string())];
        let out = wire(plain.clone(), true, Some("rose"), &rose);
        assert!(
            out.contains("D = \"rose\"") && out.contains("T = {\"rose\":\"light\"}"),
            "{out}"
        );
        assert_eq!(wire(plain.clone(), true, Some("inconnu"), &rose), plain);
        let menu =
            "<html><head></head><body><div data-revel-theme-menu></div></body></html>".to_string();
        assert!(wire(menu, true, None, &rose).contains("RevelTheme"));
    }
}
