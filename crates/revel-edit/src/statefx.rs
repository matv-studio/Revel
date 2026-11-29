//! Effets de survol et d'appui écrits dans les états du calque (D-207, choix de l'utilisateur
//! 29/11/2026) : les animations prêtes à l'emploi d'Interactions › Survol et Appui deviennent des
//! déclarations de l'état `:hover` ou `:active` de la classe du calque, avec la transition sur son
//! état normal. Elles restent visibles et modifiables dans Styles (menu d'état) ; Interactions les
//! reconnaît en relisant ces déclarations. Mêmes valeurs que le script du site (`animations.js`,
//! fonction `active`) pour une intensité `k` (100 % = 1).
//!
//! « Suivre le curseur » reste une animation du script (aucun équivalent en CSS).

use revel_model::Decl;

/// Courbes nommées (comme `animations.js`).
pub const EASES: &[(&str, &str)] = &[
    ("smooth", "cubic-bezier(.22,1,.36,1)"),
    ("bounce", "cubic-bezier(.34,1.56,.64,1)"),
    ("ease", "cubic-bezier(.65,0,.35,1)"),
    ("linear", "linear"),
];

/// État CSS d'une famille d'effets.
pub fn state_of(family: &str) -> Option<&'static str> {
    match family {
        "hover" => Some(":hover"),
        "press" => Some(":active"),
        _ => None,
    }
}

/// Effet prêt à l'emploi écrit en CSS.
#[derive(Debug, Clone, PartialEq)]
pub struct Fx {
    /// `hover` ou `press`.
    pub family: String,
    pub preset: String,
    /// Intensité en % (100 : valeur de référence).
    pub amount: f64,
    /// Durée de la transition (s).
    pub dur: f64,
    /// Courbe : nom de `EASES` ou valeur CSS.
    pub ease: String,
}

impl Fx {
    pub fn new(family: &str, preset: &str) -> Self {
        let dur = if family == "press" { 0.12 } else { 0.25 };
        Self {
            family: family.into(),
            preset: preset.into(),
            amount: 100.0,
            dur,
            ease: "smooth".into(),
        }
    }
}

/// Effet qui s'écrit en CSS (les autres restent des animations du script).
pub fn css_preset(family: &str, preset: &str) -> bool {
    matches!(
        (family, preset),
        (
            "hover",
            "grow" | "shrink" | "lift" | "shadow" | "dim" | "tilt" | "brighten" | "underline"
        ) | ("press", "press" | "squish" | "push")
    )
}

fn num(v: f64) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    let s = format!("{r}");
    if s == "-0" { "0".into() } else { s }
}

fn decl(prop: &str, value: String) -> Decl {
    Decl {
        prop: prop.into(),
        value,
        important: false,
    }
}

/// Déclarations de l'état (survol, appui) d'un effet.
pub fn state_decls(fx: &Fx) -> Vec<Decl> {
    let k = fx.amount / 100.0;
    match (fx.family.as_str(), fx.preset.as_str()) {
        ("hover", "grow") => vec![decl("transform", format!("scale({})", num(1.0 + 0.05 * k)))],
        ("hover", "shrink") => vec![decl("transform", format!("scale({})", num(1.0 - 0.05 * k)))],
        ("hover", "lift") => vec![
            decl("transform", format!("translateY({}px)", num(-6.0 * k))),
            decl(
                "box-shadow",
                format!(
                    "0 {}px {}px rgba(0,0,0,.18)",
                    (12.0 * k).round(),
                    (28.0 * k).round()
                ),
            ),
        ],
        ("hover", "shadow") => vec![decl(
            "box-shadow",
            format!(
                "0 {}px {}px rgba(0,0,0,.22)",
                (16.0 * k).round(),
                (40.0 * k).round()
            ),
        )],
        ("hover", "dim") => vec![decl("opacity", num((1.0 - 0.3 * k).max(0.0)))],
        ("hover", "tilt") => vec![decl("transform", format!("rotate({}deg)", num(3.0 * k)))],
        ("hover", "brighten") => vec![decl(
            "filter",
            format!("brightness({})", num(1.0 + 0.15 * k)),
        )],
        ("hover", "underline") => vec![decl("background-size", "100% 1px".into())],
        ("press", "press") => vec![decl("transform", format!("scale({})", num(1.0 - 0.05 * k)))],
        ("press", "squish") => vec![decl(
            "transform",
            format!("scale({}, {})", num(1.0 + 0.04 * k), num(1.0 - 0.08 * k)),
        )],
        ("press", "push") => vec![decl("transform", format!("translateY({}px)", num(2.0 * k)))],
        _ => Vec::new(),
    }
}

/// Déclarations de l'état normal nécessaires à l'effet (soulignement dessiné par un dégradé).
pub fn base_decls(fx: &Fx) -> Vec<Decl> {
    match fx.preset.as_str() {
        "underline" => vec![
            decl(
                "background-image",
                "linear-gradient(currentColor, currentColor)".into(),
            ),
            decl("background-repeat", "no-repeat".into()),
            decl("background-position", "0 100%".into()),
            decl("background-size", "0% 1px".into()),
        ],
        _ => Vec::new(),
    }
}

/// Courbe CSS d'un nom (ou la valeur telle quelle).
pub fn ease_css(ease: &str) -> String {
    EASES
        .iter()
        .find(|(n, _)| *n == ease)
        .map(|(_, v)| v.to_string())
        .unwrap_or_else(|| ease.to_string())
}

/// Nom d'une courbe CSS connue.
fn ease_name(css: &str) -> String {
    let c = css.replace(' ', "");
    EASES
        .iter()
        .find(|(_, v)| v.replace(' ', "") == c)
        .map(|(n, _)| n.to_string())
        .unwrap_or_else(|| css.to_string())
}

/// Parties d'une valeur `transition` (virgules hors parenthèses).
fn split_top(v: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    for c in v.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// Propriété d'une partie de `transition` (`all` si absente).
fn part_prop(part: &str) -> String {
    part.split_whitespace()
        .find(|w| {
            !w.chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit() || c == '.')
        })
        .filter(|w| !w.contains('('))
        .unwrap_or("all")
        .to_string()
}

/// Transition de l'état normal : celles des propriétés de l'effet remplacées ou ajoutées, les
/// autres gardées. `None` : plus de transition.
pub fn merge_transition(
    existing: Option<&str>,
    props: &[String],
    fx: Option<&Fx>,
) -> Option<String> {
    let mut parts: Vec<String> = existing
        .map(split_top)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| !props.contains(&part_prop(p)) && p != "none")
        .collect();
    if let Some(fx) = fx {
        for p in props {
            parts.push(format!("{p} {}s {}", num(fx.dur), ease_css(&fx.ease)));
        }
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Propriétés animées d'un effet.
pub fn props_of(fx: &Fx) -> Vec<String> {
    let mut v: Vec<String> = state_decls(fx).into_iter().map(|d| d.prop).collect();
    v.dedup();
    v
}

fn parse_fn(v: &str, name: &str) -> Option<Vec<f64>> {
    let s = v.trim().strip_prefix(name)?.trim().strip_prefix('(')?;
    let inner = s.strip_suffix(')')?;
    inner
        .split(',')
        .map(|x| {
            x.trim()
                .trim_end_matches("px")
                .trim_end_matches("deg")
                .parse::<f64>()
                .ok()
        })
        .collect()
}

fn shadow_y(v: &str) -> Option<f64> {
    let mut w = v.split_whitespace();
    let x = w.next()?;
    (x == "0" || x == "0px").then_some(())?;
    w.next()?.trim_end_matches("px").parse().ok()
}

/// Effet reconnu dans les déclarations d'un état, avec la transition de l'état normal.
pub fn read(family: &str, state: &[Decl], transition: Option<&str>) -> Option<Fx> {
    let get = |p: &str| {
        state
            .iter()
            .find(|d| d.prop == p)
            .map(|d| d.value.trim().to_string())
    };
    let props: Vec<&str> = state.iter().map(|d| d.prop.as_str()).collect();
    let only = |ps: &[&str]| props.len() == ps.len() && props.iter().all(|p| ps.contains(p));
    let (preset, k) = match family {
        "hover" => {
            if only(&["transform"]) {
                let t = get("transform")?;
                if let Some(v) = parse_fn(&t, "scale").filter(|v| v.len() == 1) {
                    if v[0] >= 1.0 {
                        ("grow", (v[0] - 1.0) / 0.05)
                    } else {
                        ("shrink", (1.0 - v[0]) / 0.05)
                    }
                } else if let Some(v) = parse_fn(&t, "rotate").filter(|v| v.len() == 1) {
                    ("tilt", v[0] / 3.0)
                } else {
                    return None;
                }
            } else if only(&["transform", "box-shadow"]) {
                let v = parse_fn(&get("transform")?, "translateY")?;
                ("lift", -v.first()? / 6.0)
            } else if only(&["box-shadow"]) {
                ("shadow", shadow_y(&get("box-shadow")?)? / 16.0)
            } else if only(&["opacity"]) {
                ("dim", (1.0 - get("opacity")?.parse::<f64>().ok()?) / 0.3)
            } else if only(&["filter"]) {
                (
                    "brighten",
                    (parse_fn(&get("filter")?, "brightness")?.first()? - 1.0) / 0.15,
                )
            } else if only(&["background-size"]) && get("background-size")? == "100% 1px" {
                ("underline", 1.0)
            } else {
                return None;
            }
        }
        "press" => {
            if !only(&["transform"]) {
                return None;
            }
            let t = get("transform")?;
            if let Some(v) = parse_fn(&t, "scale") {
                match v.as_slice() {
                    [s] => ("press", (1.0 - s) / 0.05),
                    [x, _] => ("squish", (x - 1.0) / 0.04),
                    _ => return None,
                }
            } else {
                ("push", parse_fn(&t, "translateY")?.first()? / 2.0)
            }
        }
        _ => return None,
    };
    let mut fx = Fx::new(family, preset);
    fx.amount = (k * 100.0).round();
    let prop = props.first().copied().unwrap_or("transform");
    if let Some(part) = transition
        .map(split_top)
        .unwrap_or_default()
        .into_iter()
        .find(|p| part_prop(p) == prop || part_prop(p) == "all")
    {
        let mut words = part.split_whitespace().filter(|w| *w != prop);
        if let Some(d) = words.next() {
            fx.dur = if let Some(ms) = d.strip_suffix("ms") {
                ms.parse::<f64>().unwrap_or(fx.dur * 1000.0) / 1000.0
            } else {
                d.trim_end_matches('s').parse().unwrap_or(fx.dur)
            };
        }
        let rest: Vec<&str> = words.collect();
        if !rest.is_empty() {
            fx.ease = ease_name(&rest.join(" "));
        }
    }
    Some(fx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effets_ecrits_puis_relus() {
        for (f, presets) in [
            (
                "hover",
                &[
                    "grow",
                    "shrink",
                    "lift",
                    "shadow",
                    "dim",
                    "tilt",
                    "brighten",
                    "underline",
                ][..],
            ),
            ("press", &["press", "squish", "push"][..]),
        ] {
            for p in presets {
                let mut fx = Fx::new(f, p);
                if *p != "underline" {
                    fx.amount = 150.0;
                }
                fx.dur = 0.4;
                fx.ease = "bounce".into();
                let t = merge_transition(Some("color .2s ease"), &props_of(&fx), Some(&fx));
                let back =
                    read(f, &state_decls(&fx), t.as_deref()).unwrap_or_else(|| panic!("{f}:{p}"));
                assert_eq!(back, fx, "{f}:{p}");
                assert!(t.unwrap().starts_with("color .2s ease, "));
            }
        }
    }

    #[test]
    fn transition_retiree() {
        let fx = Fx::new("hover", "grow");
        let t = merge_transition(
            Some("transform 0.25s cubic-bezier(.22,1,.36,1), color .2s"),
            &props_of(&fx),
            None,
        );
        assert_eq!(t.as_deref(), Some("color .2s"));
        assert_eq!(
            merge_transition(Some("transform .3s"), &props_of(&fx), None),
            None
        );
        assert!(read("hover", &[decl("color", "red".into())], None).is_none());
    }
}
