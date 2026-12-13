//! Allure du lecteur vidéo (D-230) : « Native » (commandes du navigateur), « Minimal » ou
//! « Cinema » (commandes de Revel, réglables par « Advanced »). Rangée sur le bloc du lecteur :
//! `data-revel-skin="minimal|cinema"` et, réglages avancés, `data-revel-skin-opts`
//! (`clé:valeur;…`). YouTube et Vimeo gardent leur propre lecteur.

/// Allure choisie (absente : « Native »).
pub const SKIN_ATTR: &str = "data-revel-skin";
/// Réglages avancés de l'allure (absents : ceux de l'allure).
pub const SKIN_OPTS_ATTR: &str = "data-revel-skin-opts";

/// Bouton de lecture au centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Play {
    Round,
    Square,
    None,
}

/// Forme de la barre de commandes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Pill,
    Square,
    Wide,
}

/// Réglages d'une allure du lecteur.
#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    pub accent: String,
    pub bar: String,
    pub icons: String,
    /// Icônes pleines (sinon au trait).
    pub solid: bool,
    pub play: Play,
    /// Taille du bouton de lecture (px).
    pub size: u32,
    pub shape: Shape,
    pub time: bool,
    pub volume: bool,
    pub fullscreen: bool,
    pub speed: bool,
    /// Commandes cachées après ce nombre de secondes sans mouvement (0 : jamais).
    pub hide: f64,
}

impl Skin {
    /// Réglages d'une allure (`minimal`, `cinema`) ; `None` : « Native ».
    pub fn preset(name: &str) -> Option<Skin> {
        let cinema = match name {
            "cinema" => true,
            "minimal" => false,
            _ => return None,
        };
        Some(Skin {
            accent: "#ffffff".into(),
            bar: if cinema {
                "#10101099".into()
            } else {
                "#00000000".into()
            },
            icons: "#ffffff".into(),
            solid: false,
            play: if cinema { Play::Round } else { Play::None },
            size: if cinema { 64 } else { 56 },
            shape: if cinema { Shape::Pill } else { Shape::Wide },
            time: true,
            volume: true,
            fullscreen: true,
            speed: false,
            hide: 2.0,
        })
    }

    /// Allure `name` et ses réglages avancés écrits (`clé:valeur;…`) ; valeurs inconnues ignorées.
    pub fn parse(name: &str, opts: Option<&str>) -> Option<Skin> {
        let mut s = Skin::preset(name)?;
        for part in opts.unwrap_or("").split(';') {
            let Some((k, v)) = part.split_once(':') else {
                continue;
            };
            let v = v.trim();
            match k.trim() {
                "accent" if color_ok(v) => s.accent = v.into(),
                "bar" if color_ok(v) => s.bar = v.into(),
                "icons" if color_ok(v) => s.icons = v.into(),
                "icon" => s.solid = v == "solid",
                "play" => {
                    s.play = match v {
                        "square" => Play::Square,
                        "none" => Play::None,
                        _ => Play::Round,
                    }
                }
                "size" => {
                    if let Ok(n) = v.parse::<u32>() {
                        s.size = n.clamp(24, 160);
                    }
                }
                "shape" => {
                    s.shape = match v {
                        "square" => Shape::Square,
                        "wide" => Shape::Wide,
                        _ => Shape::Pill,
                    }
                }
                "show" => {
                    let has = |x: &str| v.split(',').any(|p| p.trim() == x);
                    s.time = has("time");
                    s.volume = has("volume");
                    s.fullscreen = has("fullscreen");
                    s.speed = has("speed");
                }
                "hide" => {
                    if let Ok(n) = v.parse::<f64>() {
                        s.hide = n.clamp(0.0, 60.0);
                    }
                }
                _ => {}
            }
        }
        Some(s)
    }

    /// Réglages écrits dans `data-revel-skin-opts`.
    pub fn write(&self) -> String {
        let mut show = Vec::new();
        for (on, k) in [
            (self.time, "time"),
            (self.volume, "volume"),
            (self.fullscreen, "fullscreen"),
            (self.speed, "speed"),
        ] {
            if on {
                show.push(k);
            }
        }
        format!(
            "accent:{};bar:{};icons:{};icon:{};play:{};size:{};shape:{};show:{};hide:{}",
            self.accent,
            self.bar,
            self.icons,
            if self.solid { "solid" } else { "line" },
            match self.play {
                Play::Round => "round",
                Play::Square => "square",
                Play::None => "none",
            },
            self.size,
            match self.shape {
                Shape::Pill => "pill",
                Shape::Square => "square",
                Shape::Wide => "wide",
            },
            show.join(","),
            fmt(self.hide)
        )
    }

    /// Variables CSS du bloc (couverture avant la lecture, sans script).
    pub fn css_vars(&self) -> String {
        format!(
            "--rv-pl-accent:{};--rv-pl-bar:{};--rv-pl-icons:{};--rv-pl-size:{}px;--rv-pl-radius:{};--rv-pl-play:{}",
            self.accent,
            self.bar,
            self.icons,
            self.size,
            if self.play == Play::Square {
                "14px"
            } else {
                "50%"
            },
            if self.play == Play::None {
                "none"
            } else {
                "grid"
            }
        )
    }
}

fn fmt(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// Couleur écrite sans caractère qui casserait l'attribut ou la feuille de style.
fn color_ok(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 64
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "#(),.% -".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allures_du_lecteur() {
        assert!(Skin::preset("native").is_none());
        let c = Skin::preset("cinema").unwrap();
        assert_eq!((c.play, c.shape, c.size), (Play::Round, Shape::Pill, 64));
        // Écriture relue à l'identique.
        let mut m = Skin::preset("minimal").unwrap();
        m.speed = true;
        m.solid = true;
        m.hide = 1.5;
        m.accent = "#e06b9a".into();
        assert_eq!(Skin::parse("minimal", Some(&m.write())).unwrap(), m);
        // Valeurs refusées ignorées, bornes.
        let s = Skin::parse(
            "cinema",
            Some("accent:red}body{;size:999;play:square;show:time"),
        )
        .unwrap();
        assert_eq!(
            (s.accent.as_str(), s.size, s.play),
            ("#ffffff", 160, Play::Square)
        );
        assert!(s.time && !s.volume && !s.fullscreen);
        assert!(
            c.css_vars()
                .contains("--rv-pl-size:64px;--rv-pl-radius:50%;--rv-pl-play:grid")
        );
    }
}
