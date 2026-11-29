//! Thèmes de couleurs du site (D-207).
//!
//! Les couleurs du site sont des variables de `:root`. Le thème clair est leur valeur de base, le
//! thème sombre leur valeur dans `@media (prefers-color-scheme: dark) { :root { … } }` (D-115),
//! suivi par l'appareil du visiteur. Un thème ajouté (« Rose ») part du clair ou du sombre : ses
//! valeurs vont dans `:root[data-revel-theme="rose"]`, posé sur `<html>` par le sélecteur de
//! thème du site, ou dès la première visite quand il est le thème par défaut. Chaque thème a une
//! luminance et un contraste appliqués à toutes ses couleurs (OKLCH), sans perte : les couleurs
//! d'avant réglage sont gardées dans les réglages du site.

use crate::Command;
use crate::style::{find_rule, root_rule, root_vars, style_command};
use revel_model::{Decl, Node, Site, StyleItem, StyleRule, Theme};
use revel_style::values::color::{Rgba, contrast};
use std::collections::BTreeMap;

/// Requête média du mode sombre.
pub const DARK: &str = "(prefers-color-scheme: dark)";

/// Sélecteur des valeurs d'un thème ajouté.
pub fn selector(id: &str) -> String {
    format!(":root[data-revel-theme=\"{id}\"]")
}

/// Thème tel que l'interface le montre.
#[derive(Debug, Clone, PartialEq)]
pub struct Info {
    pub id: String,
    /// Nom donné (vide : nom par défaut du thème clair ou sombre).
    pub name: String,
    /// `light` ou `dark` : thème de départ (le sien pour les thèmes de base).
    pub from: String,
    pub base: bool,
    pub luminance: i32,
    pub contrast: i32,
    pub offered: bool,
}

/// Réglages d'un thème.
pub fn setting<'a>(site: &'a Site, id: &str) -> Option<&'a Theme> {
    site.settings.themes.iter().find(|t| t.id == id)
}

/// Le site a des couleurs pour le mode sombre.
pub fn has_dark(site: &Site) -> bool {
    find_rule(site, ":root", &Some(DARK.into())).is_some()
}

/// Thèmes du site : clair, sombre s'il existe, thèmes ajoutés.
pub fn list(site: &Site) -> Vec<Info> {
    let info = |id: &str, from: &str, base: bool| {
        let t = setting(site, id);
        Info {
            id: id.to_string(),
            name: t.map(|t| t.name.clone()).unwrap_or_default(),
            from: t
                .map(|t| t.from.clone())
                .filter(|f| !f.is_empty())
                .unwrap_or_else(|| from.to_string()),
            base,
            luminance: t.map(|t| t.luminance).unwrap_or(0),
            contrast: t.map(|t| t.contrast).unwrap_or(0),
            offered: t.is_none_or(|t| t.offered) || base,
        }
    };
    let mut v = vec![info("light", "light", true)];
    if has_dark(site) {
        v.push(info("dark", "dark", true));
    }
    for t in &site.settings.themes {
        if t.id != "light" && t.id != "dark" {
            v.push(info(&t.id, "light", false));
        }
    }
    v
}

/// Couleurs du site : variables de `:root` (de base) dont la valeur est une couleur.
pub fn color_vars(site: &Site) -> Vec<String> {
    root_vars(site, &None)
        .into_iter()
        .filter(|d| Rgba::parse(&d.value).is_some())
        .map(|d| d.prop)
        .collect()
}

/// Déclarations écrites pour un thème.
fn written_all(site: &Site, id: &str) -> Vec<Decl> {
    match id {
        "light" => root_vars(site, &None),
        "dark" => root_vars(site, &Some(DARK.into())),
        x => find_rule(site, &selector(x), &None)
            .map(|r| r.decls)
            .unwrap_or_default(),
    }
}

/// Valeur d'une couleur écrite pour un thème.
pub fn written(site: &Site, id: &str, var: &str) -> Option<String> {
    written_all(site, id)
        .into_iter()
        .rev()
        .find(|d| d.prop == var)
        .map(|d| d.value)
}

/// Valeur d'une couleur dans un thème : écrite, sinon celle du thème dont il part.
pub fn shown(site: &Site, id: &str, var: &str) -> Option<String> {
    written(site, id, var).or_else(|| match id {
        "light" => None,
        "dark" => written(site, "light", var),
        x => {
            let from = setting(site, x).map(|t| t.from.clone()).unwrap_or_default();
            if from == "dark" {
                shown(site, "dark", var)
            } else {
                written(site, "light", var)
            }
        }
    })
}

/// Couleurs d'un thème (toutes les variables de couleur du site).
pub fn values(site: &Site, id: &str) -> Vec<(String, String)> {
    color_vars(site)
        .into_iter()
        .filter_map(|v| shown(site, id, &v).map(|x| (v, x)))
        .collect()
}

/// Commandes qui écrivent des valeurs dans un thème (`None` : retirée).
fn write(site: &Site, id: &str, list: &[(String, Option<String>)]) -> Vec<Command> {
    match id {
        "light" | "dark" => {
            let media = (id == "dark").then(|| DARK.to_string());
            // Clair : chaque variable dans la règle `:root` qui la déclare (D-179).
            let mut tmp = site.clone();
            let mut out = Vec::new();
            for (var, value) in list {
                let rule = root_rule(&tmp, &media, var);
                if let Some(c) = style_command(
                    rule,
                    ":root".into(),
                    media.clone(),
                    vec![(var.clone(), value.clone())],
                ) {
                    if crate::apply(&mut tmp, &c).is_err() {
                        continue;
                    }
                    out.push(c);
                }
            }
            out
        }
        x => style_command(
            find_rule(site, &selector(x), &None),
            selector(x),
            None,
            list.to_vec(),
        )
        .into_iter()
        .collect(),
    }
}

fn to_css(c: Rgba) -> String {
    if c.alpha() >= 1.0 {
        c.hex6()
    } else {
        c.to_css()
    }
}

/// Couleur avec la luminance et le contraste d'un thème (en %, clarté OKLCH) : contraste autour
/// du gris moyen, puis luminance ajoutée.
pub fn adjust(value: &str, luminance: i32, contrast: i32) -> String {
    let Some(c) = Rgba::parse(value) else {
        return value.to_string();
    };
    if luminance == 0 && contrast == 0 {
        return value.to_string();
    }
    let (l, ch, h) = c.to_oklch();
    let k = 1.0 + f64::from(contrast) / 100.0;
    let l2 = 0.5 + (l - 0.5) * k + f64::from(luminance) / 100.0;
    to_css(Rgba::from_oklch(l2, ch, h, c.a))
}

/// Inverse de [`adjust`] : couleur d'avant réglage d'une couleur saisie dans un thème réglé.
pub fn unadjust(value: &str, luminance: i32, contrast: i32) -> String {
    let Some(c) = Rgba::parse(value) else {
        return value.to_string();
    };
    if luminance == 0 && contrast == 0 {
        return value.to_string();
    }
    let (l, ch, h) = c.to_oklch();
    let k = (1.0 + f64::from(contrast) / 100.0).max(0.05);
    let l0 = 0.5 + (l - f64::from(luminance) / 100.0 - 0.5) / k;
    to_css(Rgba::from_oklch(l0, ch, h, c.a))
}

/// Liste des réglages de thèmes avec `t` mis à jour (ajouté s'il n'y était pas). Un thème de
/// base sans nom ni réglage n'y est pas gardé.
fn with_setting(site: &Site, t: Theme) -> Vec<Theme> {
    let mut v = site.settings.themes.clone();
    let plain = (t.id == "light" || t.id == "dark")
        && t.name.is_empty()
        && t.luminance == 0
        && t.contrast == 0;
    match v.iter_mut().position(|x| x.id == t.id) {
        Some(i) if plain => {
            v.remove(i);
        }
        Some(i) => v[i] = t,
        None if plain => {}
        None => v.push(t),
    }
    v
}

fn setting_or_new(site: &Site, id: &str) -> Theme {
    setting(site, id).cloned().unwrap_or_else(|| Theme {
        id: id.to_string(),
        from: if id == "dark" { "dark" } else { "light" }.into(),
        offered: true,
        ..Default::default()
    })
}

/// Couleur réglée dans un thème (`None` : retirée, le thème reprend celle dont il part). Thème
/// réglé (luminance, contraste) : la valeur saisie est celle montrée ; celle d'avant réglage est
/// gardée pour les réglages suivants.
pub fn set_color(site: &Site, id: &str, var: &str, value: Option<String>) -> Vec<Command> {
    let mut cmds = write(site, id, &[(var.to_string(), value.clone())]);
    if let Some(t) = setting(site, id)
        && !t.base.is_empty()
    {
        let mut t = t.clone();
        match value {
            Some(v) => {
                t.base
                    .insert(var.to_string(), unadjust(&v, t.luminance, t.contrast));
            }
            None => {
                t.base.remove(var);
            }
        }
        cmds.push(Command::SetThemes {
            themes: with_setting(site, t),
        });
    }
    cmds
}

/// Luminance et contraste d'un thème (en %), appliqués à toutes ses couleurs écrites.
pub fn set_adjust(site: &Site, id: &str, luminance: i32, contrast: i32) -> Vec<Command> {
    let mut t = setting_or_new(site, id);
    let base: BTreeMap<String, String> = if t.base.is_empty() {
        let colors = color_vars(site);
        written_all(site, id)
            .into_iter()
            .filter(|d| colors.contains(&d.prop) || Rgba::parse(&d.value).is_some())
            .filter(|d| d.prop.starts_with("--"))
            .map(|d| (d.prop, d.value))
            .collect()
    } else {
        t.base.clone()
    };
    let list: Vec<(String, Option<String>)> = base
        .iter()
        .map(|(k, v)| (k.clone(), Some(adjust(v, luminance, contrast))))
        .collect();
    let mut cmds = write(site, id, &list);
    t.luminance = luminance;
    t.contrast = contrast;
    t.base = if luminance == 0 && contrast == 0 {
        BTreeMap::new()
    } else {
        base
    };
    cmds.push(Command::SetThemes {
        themes: with_setting(site, t),
    });
    cmds
}

/// Identifiant libre pour un thème nommé `name`.
pub fn free_id(site: &Site, name: &str) -> String {
    let base = match revel_model::slugify(name) {
        s if s.is_empty() => "theme".to_string(),
        s => s,
    };
    let taken = |x: &str| {
        matches!(x, "light" | "dark" | "auto") || site.settings.themes.iter().any(|t| t.id == x)
    };
    let mut id = base.clone();
    let mut n = 2;
    while taken(&id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

fn decl(prop: &str, value: &str) -> Decl {
    Decl {
        prop: prop.to_string(),
        value: value.to_string(),
        important: false,
    }
}

/// Thème ajouté : nom, thème de départ, couleurs. Proposé par le sélecteur de thème.
pub fn create(
    site: &Site,
    name: &str,
    from: &str,
    palette: &[(String, String)],
) -> (String, Vec<Command>) {
    let id = free_id(site, name);
    let from = if from == "dark" { "dark" } else { "light" };
    let mut decls = vec![decl("color-scheme", from)];
    decls.extend(palette.iter().map(|(k, v)| decl(k, v)));
    let index = site.stylesheet.as_ref().map(|s| s.items.len()).unwrap_or(0);
    let rid = revel_model::ids::fresh(&site.node_ids());
    let mut themes = site.settings.themes.clone();
    themes.push(Theme {
        id: id.clone(),
        name: name.trim().to_string(),
        from: from.to_string(),
        offered: true,
        ..Default::default()
    });
    let cmds = vec![
        Command::InsertStyle {
            index,
            item: StyleItem::Rule(StyleRule {
                id: Some(rid),
                selector: selector(&id),
                media: None,
                decls,
            }),
        },
        Command::SetThemes { themes },
    ];
    (id, cmds)
}

/// Thème renommé (son identifiant ne change pas).
pub fn rename(site: &Site, id: &str, name: &str) -> Vec<Command> {
    let mut t = setting_or_new(site, id);
    t.name = name.trim().to_string();
    vec![Command::SetThemes {
        themes: with_setting(site, t),
    }]
}

/// Thème proposé ou non par le sélecteur de thème.
pub fn set_offered(site: &Site, id: &str, offered: bool) -> Vec<Command> {
    let mut t = setting_or_new(site, id);
    t.offered = offered;
    vec![Command::SetThemes {
        themes: with_setting(site, t),
    }]
}

/// Copie d'un thème (ses couleurs montrées, réglages compris).
pub fn duplicate(site: &Site, id: &str, name: &str) -> (String, Vec<Command>) {
    let from = list(site)
        .into_iter()
        .find(|t| t.id == id)
        .map(|t| t.from)
        .unwrap_or_else(|| "light".into());
    create(site, name, &from, &values(site, id))
}

/// Thème ajouté retiré : ses règles, ses réglages ; thème par défaut rendu à l'appareil.
pub fn delete(site: &Site, id: &str) -> Vec<Command> {
    let sel = selector(id);
    let mut cmds: Vec<Command> = site
        .style_rules()
        .filter(|r| r.selector == sel)
        .filter_map(|r| r.id.clone())
        .map(|rule| Command::RemoveRule { rule })
        .collect();
    if site.settings.default_scheme.as_deref() == Some(id) {
        cmds.push(Command::SetDefaultScheme { scheme: None });
    }
    cmds.push(Command::SetThemes {
        themes: site
            .settings
            .themes
            .iter()
            .filter(|t| t.id != id)
            .cloned()
            .collect(),
    });
    cmds
}

/// Thème sombre créé d'après le clair : clarté inversée (fonds sombres, texte clair), teinte et
/// chroma gardées ; couleur principale éclaircie pour rester lisible sur fond sombre.
pub fn add_dark(site: &Site) -> Vec<Command> {
    let light = values(site, "light");
    let r = roles(&light, false);
    let mut decls = vec![decl("color-scheme", "dark")];
    for (k, v) in &light {
        let Some(c) = Rgba::parse(v) else { continue };
        let (l, ch, h) = c.to_oklch();
        let accent = r.accent.as_deref() == Some(k.as_str());
        let on_accent = r.on_accent.as_deref() == Some(k.as_str());
        let out = if accent {
            Rgba::from_oklch(l.max(0.72), ch, h, c.a)
        } else if on_accent {
            c
        } else {
            // Fonds très clairs → très sombres ; textes sombres → clairs.
            Rgba::from_oklch(1.08 - l.clamp(0.0, 1.0) * 0.92, ch * 0.8, h, c.a)
        };
        decls.push(decl(k, &to_css(out)));
    }
    let index = site.stylesheet.as_ref().map(|s| s.items.len()).unwrap_or(0);
    vec![Command::InsertStyle {
        index,
        item: StyleItem::Rule(StyleRule {
            id: Some(revel_model::ids::fresh(&site.node_ids())),
            selector: ":root".into(),
            media: Some(DARK.into()),
            decls,
        }),
    }]
}

/// Thème sombre retiré : ses règles, ses réglages ; thème par défaut rendu à l'appareil.
pub fn remove_dark(site: &Site) -> Vec<Command> {
    let mut cmds: Vec<Command> = site
        .style_rules()
        .filter(|r| r.selector.trim() == ":root" && r.media.as_deref() == Some(DARK))
        .filter_map(|r| r.id.clone())
        .map(|rule| Command::RemoveRule { rule })
        .collect();
    if site.settings.default_scheme.as_deref() == Some("dark") {
        cmds.push(Command::SetDefaultScheme { scheme: None });
    }
    if setting(site, "dark").is_some() {
        cmds.push(Command::SetThemes {
            themes: site
                .settings
                .themes
                .iter()
                .filter(|t| t.id != "dark")
                .cloned()
                .collect(),
        });
    }
    cmds
}

/// Rôle des couleurs d'un thème (noms de variables), d'après leur nom, sinon leur valeur.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Roles {
    pub bg: Option<String>,
    pub surface: Option<String>,
    pub text: Option<String>,
    pub muted: Option<String>,
    pub line: Option<String>,
    pub accent: Option<String>,
    pub on_accent: Option<String>,
}

/// Rôles des couleurs `colors` (variable, valeur) ; `dark` : thème sombre (fond le plus foncé).
pub fn roles(colors: &[(String, String)], dark: bool) -> Roles {
    let name = |k: &str| k.trim_start_matches("--").to_ascii_lowercase();
    let has = |k: &str, words: &[&str]| {
        let n = name(k);
        words
            .iter()
            .any(|w| n == *w || n.split(['-', '_']).any(|p| p == *w))
    };
    let find = |words: &[&str], not: &[&str]| {
        colors
            .iter()
            .map(|(k, _)| k)
            .find(|k| has(k, words) && !has(k, not))
            .cloned()
    };
    let lum = |k: &str| {
        colors
            .iter()
            .find(|(x, _)| x == k)
            .and_then(|(_, v)| Rgba::parse(v))
    };
    let opaque: Vec<(&String, Rgba)> = colors
        .iter()
        .filter_map(|(k, v)| Rgba::parse(v).filter(|c| c.a >= 0.99).map(|c| (k, c)))
        .collect();
    // Texte sur la couleur principale : `on-accent`, `accent-ink`, `primary-text`, `brand-fg`…
    let mut r = Roles {
        on_accent: colors
            .iter()
            .map(|(k, _)| k)
            .find(|k| {
                let n = name(k);
                n.starts_with("on-")
                    || (has(k, &["accent", "primary", "brand", "main"])
                        && has(
                            k,
                            &[
                                "ink",
                                "text",
                                "fg",
                                "foreground",
                                "contrast",
                                "on",
                                "content",
                            ],
                        ))
            })
            .cloned(),
        ..Default::default()
    };
    let not_on: &[&str] = &["on", "ink", "fg", "foreground", "contrast", "content"];
    r.bg = find(
        &["bg", "background", "page", "paper", "canvas", "base"],
        not_on,
    )
    .or_else(|| {
        let mut v = opaque.clone();
        v.sort_by(|a, b| a.1.luminance().total_cmp(&b.1.luminance()));
        (if dark { v.first() } else { v.last() }).map(|(k, _)| (*k).clone())
    });
    r.surface = find(&["surface", "card", "panel", "raised", "elevated"], not_on);
    r.muted = find(
        &["muted", "subtle", "secondary", "soft", "dim", "faint"],
        not_on,
    );
    r.line = find(
        &["line", "border", "divider", "rule", "stroke", "outline"],
        not_on,
    );
    r.accent = find(
        &["accent", "primary", "brand", "main", "link", "highlight"],
        not_on,
    )
    .or_else(|| {
        opaque
            .iter()
            .max_by(|a, b| a.1.to_oklch().1.total_cmp(&b.1.to_oklch().1))
            .filter(|(_, c)| c.to_oklch().1 > 0.06)
            .map(|(k, _)| (*k).clone())
    });
    let used = [
        &r.bg,
        &r.surface,
        &r.muted,
        &r.line,
        &r.accent,
        &r.on_accent,
    ];
    r.text = find(
        &["text", "fg", "foreground", "ink", "body", "copy"],
        &["on", "muted"],
    )
    .or_else(|| {
        let bg = r.bg.as_deref().and_then(lum)?;
        opaque
            .iter()
            .filter(|(k, _)| !used.iter().any(|u| u.as_deref() == Some(k.as_str())))
            .max_by(|a, b| contrast(a.1, bg).total_cmp(&contrast(b.1, bg)))
            .map(|(k, _)| (*k).clone())
    });
    r
}

/// Réglages d'un nouveau thème.
#[derive(Debug, Clone, PartialEq)]
pub struct Params {
    /// `light` ou `dark`.
    pub from: String,
    /// Teinte donnée aux fonds, textes et filets (degrés).
    pub hue: f64,
    /// Intensité de la teinte (0-100).
    pub strength: f64,
    /// Couleur principale (boutons, liens).
    pub main: String,
    /// Luminance (en %, -30 à 30).
    pub luminance: i32,
}

/// Couleurs d'un nouveau thème d'après le thème de départ : couleurs neutres teintées (chroma
/// selon l'intensité, plus forte aux clartés moyennes), couleur principale remplacée, texte sur
/// la couleur principale choisi pour le contraste, luminance appliquée.
pub fn palette(site: &Site, p: &Params) -> Vec<(String, String)> {
    let start = values(site, if p.from == "dark" { "dark" } else { "light" });
    let r = roles(&start, p.from == "dark");
    let main = Rgba::parse(&p.main);
    let mut out: Vec<(String, String)> = Vec::new();
    for (k, v) in &start {
        let Some(c) = Rgba::parse(v) else {
            out.push((k.clone(), v.clone()));
            continue;
        };
        let (l, ch, _) = c.to_oklch();
        let is = |x: &Option<String>| x.as_deref() == Some(k.as_str());
        let col = if is(&r.accent) {
            main.unwrap_or(c)
        } else if is(&r.on_accent) {
            c
        } else if ch < 0.06 {
            // Neutre : teinté.
            let w = 0.35 + 0.65 * (1.0 - ((l - 0.5).abs() * 2.0)).clamp(0.0, 1.0);
            let chroma = p.strength.clamp(0.0, 100.0) / 100.0 * 0.12 * w;
            Rgba::from_oklch(l, chroma.max(ch), p.hue, c.a)
        } else {
            c
        };
        out.push((k.clone(), to_css(col)));
    }
    // Texte sur la couleur principale : blanc ou presque noir, le plus lisible.
    if let (Some(on), Some(m)) = (&r.on_accent, main)
        && let Some(x) = out.iter_mut().find(|(k, _)| k == on)
    {
        x.1 = to_css(on_color(m));
    }
    if p.luminance != 0 {
        for (k, v) in out.iter_mut() {
            if r.on_accent.as_deref() != Some(k.as_str()) {
                *v = adjust(v, p.luminance, 0);
            }
        }
    }
    out
}

/// Contrastes d'un thème : texte, texte atténué sur le fond ; texte sur la couleur principale.
pub fn contrasts(colors: &[(String, String)], dark: bool) -> [Option<f64>; 3] {
    let r = roles(colors, dark);
    let get = |k: &Option<String>| {
        k.as_deref()
            .and_then(|k| colors.iter().find(|(x, _)| x == k))
            .and_then(|(_, v)| Rgba::parse(v))
    };
    let pair = |a: &Option<String>, b: &Option<String>| Some(contrast(get(a)?, get(b)?));
    // Sans couleur de texte sur la principale : la plus lisible des deux (blanc, presque noir).
    let button = pair(&r.on_accent, &r.accent)
        .or_else(|| Some(contrast(on_color(get(&r.accent)?), get(&r.accent)?)));
    [pair(&r.text, &r.bg), pair(&r.muted, &r.bg), button]
}

/// Texte le plus lisible sur une couleur : blanc ou presque noir.
pub fn on_color(bg: Rgba) -> Rgba {
    let white = Rgba::rgb(255, 255, 255);
    let ink = Rgba::rgb(17, 17, 17);
    if contrast(white, bg) >= contrast(ink, bg) {
        white
    } else {
        ink
    }
}

/// Allure du sélecteur de thème.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Bouton qui passe au thème suivant.
    Button,
    /// Bouton qui ouvre la liste des thèmes.
    Menu,
    /// Un bouton par thème.
    Icons,
}

/// Réglages d'un sélecteur de thème (outil du site, D-149, D-207).
#[derive(Debug, Clone, PartialEq)]
pub struct Switch {
    pub look: Look,
    /// Thèmes proposés, dans l'ordre (`auto` : celui de l'appareil).
    pub themes: Vec<String>,
    /// Noms des thèmes écrits (sinon : pastilles ou icônes, noms en info-bulle).
    pub names: bool,
    /// Choix gardé par le navigateur.
    pub remember: bool,
}

fn attr_of<'a>(attrs: &'a [revel_model::Attr], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|a| a.name == name)
        .map(|a| a.value.as_deref().unwrap_or(""))
}

fn has_attr_inside(n: &Node, name: &str) -> bool {
    let mut found = false;
    revel_model::ids::walk(std::slice::from_ref(n), &mut |x| {
        if let Node::Element { attrs, .. } = x
            && attrs.iter().any(|a| a.name == name)
        {
            found = true;
        }
    });
    found
}

/// Réglages d'un sélecteur de thème d'après son élément racine (`None` : pas un sélecteur).
pub fn read_switch(n: &Node) -> Option<Switch> {
    let Node::Element { attrs, .. } = n else {
        return None;
    };
    let remember = attr_of(attrs, "data-revel-theme-remember") != Some("false");
    let picks = || {
        let mut v = Vec::new();
        let mut named = false;
        revel_model::ids::walk(std::slice::from_ref(n), &mut |x| {
            if let Node::Element {
                attrs: a, children, ..
            } = x
                && let Some(p) = attr_of(a, "data-revel-theme-pick")
            {
                v.push(p.to_string());
                named |= children
                    .iter()
                    .any(|c| matches!(c, Node::Text { text } if !text.trim().is_empty()));
            }
        });
        (v, named)
    };
    if attr_of(attrs, "data-revel-switch") == Some("theme") {
        let themes = attr_of(attrs, "data-revel-themes")
            .map(|t| t.split_whitespace().map(str::to_string).collect())
            .unwrap_or_else(|| vec!["light".to_string(), "dark".to_string()]);
        let names = has_attr_inside(n, "data-revel-theme-current")
            || has_attr_inside(n, "data-revel-switch-text");
        return Some(Switch {
            look: Look::Button,
            themes,
            names,
            remember,
        });
    }
    if attr_of(attrs, "data-revel-theme-menu").is_some() {
        let (themes, names) = picks();
        return Some(Switch {
            look: Look::Menu,
            themes,
            names,
            remember,
        });
    }
    if attr_of(attrs, revel_model::BASE_ATTR) == Some("theme-icons") {
        let (themes, _) = picks();
        return Some(Switch {
            look: Look::Icons,
            themes,
            names: false,
            remember,
        });
    }
    None
}

const SUN: &str = "<svg viewBox=\"0 0 24 24\" width=\"16\" height=\"16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4\"/></svg>";
const MOON: &str = "<svg viewBox=\"0 0 24 24\" width=\"16\" height=\"16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z\"/></svg>";
const AUTO: &str = "<svg viewBox=\"0 0 24 24\" width=\"16\" height=\"16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"8\"/><path d=\"M12 4a8 8 0 0 1 0 16z\" fill=\"currentColor\"/></svg>";
const CHEVRON: &str = "<svg viewBox=\"0 0 16 16\" width=\"12\" height=\"12\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M4.5 6.5l3.5 3.5 3.5-3.5\"/></svg>";

/// Pastille d'un thème : son fond et sa couleur principale (appareil : clair et sombre).
fn dot_style(site: &Site, id: &str) -> String {
    let pick = |t: &str, accent: bool| {
        let vals = values(site, t);
        let r = roles(
            &vals,
            list(site).iter().any(|x| x.id == t && x.from == "dark"),
        );
        let k = if accent { r.accent } else { r.bg };
        k.and_then(|k| vals.iter().find(|(x, _)| *x == k).map(|(_, v)| v.clone()))
            .unwrap_or_else(|| "transparent".into())
    };
    let (a, b) = if id == "auto" {
        (
            pick("light", false),
            pick(if has_dark(site) { "dark" } else { "light" }, false),
        )
    } else {
        (pick(id, false), pick(id, true))
    };
    format!("background:linear-gradient(90deg,{a} 50%,{b} 50%)")
}

/// Élément d'un sélecteur de thème : `keep` est l'élément remplacé (identifiant, classes, texte du
/// libellé gardés) ; `labels` : nom de chaque thème proposé (`auto` compris), `title` : nom du
/// sélecteur pour les lecteurs d'écran.
pub fn switch_node(
    site: &Site,
    sw: &Switch,
    labels: &[(String, String)],
    title: &str,
    keep: &Node,
) -> Node {
    use revel_model::Attr;
    let mut taken = site.node_ids();
    let mut fresh = || {
        let id = revel_model::ids::fresh(&taken);
        taken.insert(id.clone());
        Some(id)
    };
    let a = |n: &str, v: &str| Attr {
        name: n.into(),
        value: Some(v.into()),
        when: None,
    };
    let flag = |n: &str| Attr {
        name: n.into(),
        value: None,
        when: None,
    };
    let label = |t: &str| {
        labels
            .iter()
            .find(|(x, _)| x == t)
            .map(|(_, l)| l.clone())
            .unwrap_or_else(|| t.to_string())
    };
    let svg = |t: &str| match t {
        "light" => Some(SUN),
        "dark" => Some(MOON),
        "auto" => Some(AUTO),
        _ => None,
    };
    let (root_id, class) = match keep {
        Node::Element { id, attrs, .. } => {
            (id.clone(), attr_of(attrs, "class").map(str::to_string))
        }
        _ => (None, None),
    };
    let themes: Vec<String> = if sw.themes.is_empty() {
        vec!["light".into(), "dark".into()]
    } else {
        sw.themes.clone()
    };
    let mut attrs: Vec<Attr> = Vec::new();
    let base = match sw.look {
        Look::Button => "switch",
        Look::Menu => "theme-menu",
        Look::Icons => "theme-icons",
    };
    attrs.push(a(revel_model::BASE_ATTR, base));
    if let Some(c) = &class {
        attrs.push(a("class", c));
    }
    let (tag, children): (&str, Vec<Node>) = match sw.look {
        Look::Button => {
            attrs.push(a("type", "button"));
            attrs.push(a("data-revel-switch", "theme"));
            if themes != ["light", "dark"] {
                attrs.push(a("data-revel-themes", &themes.join(" ")));
            }
            attrs.push(a("aria-label", title));
            let map = themes
                .iter()
                .map(|t| format!("{t}:{}", label(t)))
                .collect::<Vec<_>>()
                .join("|");
            let children = if sw.names {
                vec![Node::Element {
                    id: fresh(),
                    tag: "span".into(),
                    attrs: vec![
                        a(revel_model::PART_ATTR, "state"),
                        flag("data-revel-theme-current"),
                        a("data-revel-theme-labels", &map),
                    ],
                    children: vec![Node::Text {
                        text: label(&themes[0]),
                    }],
                }]
            } else {
                vec![Node::Html {
                    html: AUTO.to_string(),
                }]
            };
            ("button", children)
        }
        Look::Menu => {
            attrs.push(flag("data-revel-theme-menu"));
            let current: Vec<Node> = if sw.names {
                vec![Node::Element {
                    id: fresh(),
                    tag: "span".into(),
                    attrs: vec![
                        a(revel_model::PART_ATTR, "current"),
                        flag("data-revel-theme-current"),
                    ],
                    children: vec![Node::Text {
                        text: label(&themes[0]),
                    }],
                }]
            } else {
                vec![Node::Html {
                    html: AUTO.to_string(),
                }]
            };
            let mut button_children = current;
            button_children.push(Node::Html {
                html: CHEVRON.to_string(),
            });
            let items: Vec<Node> = themes
                .iter()
                .map(|t| {
                    let mut kids = vec![Node::Element {
                        id: fresh(),
                        tag: "span".into(),
                        attrs: vec![
                            a(revel_model::PART_ATTR, "dot"),
                            a("style", &dot_style(site, t)),
                        ],
                        children: vec![],
                    }];
                    let mut at = vec![
                        a(revel_model::PART_ATTR, "item"),
                        a("type", "button"),
                        a("role", "menuitemradio"),
                        a("data-revel-theme-pick", t),
                    ];
                    if sw.names {
                        kids.push(Node::Text { text: label(t) });
                    } else {
                        at.push(a("aria-label", &label(t)));
                        at.push(a("title", &label(t)));
                    }
                    Node::Element {
                        id: fresh(),
                        tag: "button".into(),
                        attrs: at,
                        children: kids,
                    }
                })
                .collect();
            let children = vec![
                Node::Element {
                    id: fresh(),
                    tag: "button".into(),
                    attrs: vec![
                        a(revel_model::PART_ATTR, "button"),
                        a("type", "button"),
                        flag("data-revel-theme-toggle"),
                        a("aria-haspopup", "true"),
                        a("aria-expanded", "false"),
                        a("aria-label", title),
                    ],
                    children: button_children,
                },
                Node::Element {
                    id: fresh(),
                    tag: "div".into(),
                    attrs: vec![
                        a(revel_model::PART_ATTR, "list"),
                        flag("data-revel-theme-list"),
                        a("role", "menu"),
                    ],
                    children: items,
                },
            ];
            ("div", children)
        }
        Look::Icons => {
            attrs.push(a("role", "radiogroup"));
            attrs.push(a("aria-label", title));
            let children = themes
                .iter()
                .map(|t| {
                    let kid = match svg(t) {
                        Some(s) => Node::Html {
                            html: s.to_string(),
                        },
                        None => Node::Element {
                            id: fresh(),
                            tag: "span".into(),
                            attrs: vec![
                                a(revel_model::PART_ATTR, "dot"),
                                a("style", &dot_style(site, t)),
                            ],
                            children: vec![],
                        },
                    };
                    Node::Element {
                        id: fresh(),
                        tag: "button".into(),
                        attrs: vec![
                            a(revel_model::PART_ATTR, "icon"),
                            a("type", "button"),
                            a("role", "radio"),
                            a("data-revel-theme-pick", t),
                            a("aria-label", &label(t)),
                            a("title", &label(t)),
                        ],
                        children: vec![kid],
                    }
                })
                .collect();
            ("div", children)
        }
    };
    if !sw.remember {
        attrs.push(a("data-revel-theme-remember", "false"));
    }
    attrs.push(flag(revel_model::WIDGET_ATTR));
    Node::Element {
        id: root_id.or_else(&mut fresh),
        tag: tag.into(),
        attrs,
        children,
    }
}

/// Commande qui remplace le sélecteur de thème `at` par un sélecteur aux réglages `sw`.
pub fn switch_command(
    site: &Site,
    at: &crate::address::Target,
    sw: &Switch,
    labels: &[(String, String)],
    title: &str,
) -> Option<Command> {
    let keep = crate::address::node(site, at).ok()?;
    let (parent, index) = crate::address::locate(site, at).ok()?;
    Some(Command::Replace {
        parent,
        index,
        node: switch_node(site, sw, labels, title, keep),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use revel_model::Stylesheet;

    fn rule(id: &str, sel: &str, media: Option<&str>, decls: &[(&str, &str)]) -> StyleItem {
        StyleItem::Rule(StyleRule {
            id: Some(id.into()),
            selector: sel.into(),
            media: media.map(str::to_string),
            decls: decls.iter().map(|(p, v)| decl(p, v)).collect(),
        })
    }

    fn site() -> Site {
        let mut s = Site::new("a", "fr");
        s.stylesheet = Some(Stylesheet {
            url: "/s.css".into(),
            source: None,
            items: vec![
                rule(
                    "r1",
                    ":root",
                    None,
                    &[
                        ("--bg", "#f6f4ef"),
                        ("--text", "#14130f"),
                        ("--muted", "#66625a"),
                        ("--line", "rgba(20, 19, 15, 0.1)"),
                        ("--accent", "#3048d4"),
                        ("--on-accent", "#ffffff"),
                        ("--max", "1200px"),
                    ],
                ),
                rule(
                    "r2",
                    ":root",
                    Some(DARK),
                    &[("--bg", "#0f0f12"), ("--text", "#f3f2ee")],
                ),
            ],
        });
        s
    }

    fn run(s: &mut Site, f: impl FnOnce(&Site) -> Vec<Command>) {
        let commands = f(s);
        crate::apply(s, &Command::Batch { commands }).unwrap();
    }

    #[test]
    fn roles_et_contrastes() {
        let s = site();
        let light = values(&s, "light");
        assert_eq!(light.len(), 6, "taille hors des couleurs");
        let r = roles(&light, false);
        assert_eq!(r.bg.as_deref(), Some("--bg"));
        assert_eq!(r.text.as_deref(), Some("--text"));
        assert_eq!(r.accent.as_deref(), Some("--accent"));
        assert_eq!(r.on_accent.as_deref(), Some("--on-accent"));
        let ink = roles(
            &[
                ("--bg".into(), "#fff".into()),
                ("--accent".into(), "#3048d4".into()),
                ("--accent-ink".into(), "#ffffff".into()),
                ("--text".into(), "#111".into()),
            ],
            false,
        );
        assert_eq!(ink.on_accent.as_deref(), Some("--accent-ink"));
        assert_eq!(ink.accent.as_deref(), Some("--accent"));
        let [t, m, a] = contrasts(&light, false);
        assert!(t.unwrap() > 15.0 && m.unwrap() > 4.5 && a.unwrap() > 4.5);
        // Sombre : valeur écrite, sinon celle du clair.
        assert_eq!(shown(&s, "dark", "--bg").as_deref(), Some("#0f0f12"));
        assert_eq!(shown(&s, "dark", "--accent").as_deref(), Some("#3048d4"));
    }

    #[test]
    fn theme_ajoute() {
        let mut s = site();
        let p = Params {
            from: "light".into(),
            hue: 350.0,
            strength: 60.0,
            main: "#e11d74".into(),
            luminance: 0,
        };
        let pal = palette(&s, &p);
        let get = |k: &str| pal.iter().find(|(x, _)| x == k).unwrap().1.clone();
        assert_eq!(get("--accent"), "#e11d74");
        let (_, c, h) = Rgba::parse(&get("--bg")).unwrap().to_oklch();
        assert!(c > 0.01 && (h - 350.0).abs() < 5.0, "fond teinté : {c} {h}");
        assert_eq!(get("--on-accent"), "#ffffff");
        let (id, cmds) = create(&s, "Rose", "light", &pal);
        assert_eq!(id, "rose");
        run(&mut s, |_| cmds);
        assert_eq!(written(&s, "rose", "--accent").as_deref(), Some("#e11d74"));
        assert_eq!(list(&s).len(), 3);
        // Couleur réglée une à une.
        run(&mut s, |s| {
            set_color(s, "rose", "--accent", Some("#c0105c".into()))
        });
        assert_eq!(written(&s, "rose", "--accent").as_deref(), Some("#c0105c"));
        // Thème par défaut, puis retiré : défaut rendu à l'appareil.
        run(&mut s, |_| {
            vec![Command::SetDefaultScheme {
                scheme: Some("rose".into()),
            }]
        });
        let (copy, cmds) = duplicate(&s, "rose", "Rose 2");
        run(&mut s, |_| cmds);
        assert_eq!(written(&s, &copy, "--accent").as_deref(), Some("#c0105c"));
        run(&mut s, |s| delete(s, "rose"));
        assert!(s.settings.default_scheme.is_none() && written(&s, "rose", "--bg").is_none());
        assert_eq!(free_id(&s, "Rose"), "rose");
    }

    /// Luminance et contraste : appliqués depuis les couleurs d'avant réglage (aucune dérive).
    #[test]
    fn luminance_sans_derive() {
        let mut s = site();
        let before = written(&s, "light", "--bg").unwrap();
        run(&mut s, |s| set_adjust(s, "light", -10, 0));
        let darker = written(&s, "light", "--bg").unwrap();
        assert_ne!(darker, before);
        run(&mut s, |s| set_adjust(s, "light", 8, 20));
        run(&mut s, |s| set_adjust(s, "light", 0, 0));
        assert_eq!(written(&s, "light", "--bg").unwrap(), before);
        assert!(
            s.settings.themes.is_empty(),
            "thème de base sans réglage : rien gardé"
        );
        // Couleur saisie pendant un réglage : gardée d'avant réglage.
        run(&mut s, |s| set_adjust(s, "light", 10, 0));
        run(&mut s, |s| {
            set_color(s, "light", "--text", Some("#333333".into()))
        });
        run(&mut s, |s| set_adjust(s, "light", 0, 0));
        let t = written(&s, "light", "--text").unwrap();
        let back = Rgba::parse(&t).unwrap().to_oklch().0;
        let want = Rgba::parse("#333333").unwrap().to_oklch().0 - 0.10;
        assert!((back - want).abs() < 0.01, "{t}");
        assert!(written(&s, "light", "--max").is_some());
    }

    #[test]
    fn sombre_ajoute_et_retire() {
        let mut s = site();
        run(&mut s, remove_dark);
        assert!(!has_dark(&s));
        run(&mut s, add_dark);
        assert!(has_dark(&s));
        let bg = Rgba::parse(&written(&s, "dark", "--bg").unwrap()).unwrap();
        let text = Rgba::parse(&written(&s, "dark", "--text").unwrap()).unwrap();
        assert!(bg.luminance() < 0.05 && text.luminance() > 0.6);
        assert!(contrast(text, bg) > 10.0);
    }

    /// Sélecteur de thème : relu d'après son élément, refait dans une autre allure.
    #[test]
    fn selecteur_de_theme() {
        let mut s = site();
        let (_, cmds) = create(&s, "Rose", "light", &values(&s, "light"));
        run(&mut s, |_| cmds);
        let labels: Vec<(String, String)> = [
            ("auto", "Device"),
            ("light", "Light"),
            ("dark", "Dark"),
            ("rose", "Rose"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        let keep = Node::Element {
            id: Some("sw".into()),
            tag: "button".into(),
            attrs: vec![revel_model::Attr {
                name: "data-revel-switch".into(),
                value: Some("theme".into()),
                when: None,
            }],
            children: vec![],
        };
        assert_eq!(read_switch(&keep).unwrap().themes, vec!["light", "dark"]);
        for look in [Look::Button, Look::Menu, Look::Icons] {
            let sw = Switch {
                look,
                themes: vec!["auto".into(), "light".into(), "rose".into()],
                names: true,
                remember: false,
            };
            let n = switch_node(&s, &sw, &labels, "Theme", &keep);
            assert_eq!(revel_model::ids::node_id(&n), Some("sw"));
            let back = read_switch(&n).unwrap();
            assert_eq!(back.look, look);
            assert_eq!(back.themes, sw.themes, "{look:?}");
            assert!(!back.remember);
            assert!(revel_model::is_widget(&n));
        }
        let html = serde_json::to_string(&switch_node(
            &s,
            &Switch {
                look: Look::Menu,
                themes: vec!["rose".into()],
                names: true,
                remember: true,
            },
            &labels,
            "Theme",
            &keep,
        ))
        .unwrap();
        assert!(
            html.contains("data-revel-theme-pick")
                && html.contains("Rose")
                && html.contains("linear-gradient")
        );
    }
}
