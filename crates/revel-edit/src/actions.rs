//! Interactions entre éléments (6.3) : un élément déclenche des actions sur lui-même ou sur
//! d'autres éléments, sans code (comme les interactions de Webflow). Elles sont écrites dans
//! l'attribut `data-revel-on` de l'élément déclencheur, une par point-virgule :
//!
//! `click class:is-open #menu; scroll:80 class:is-solid self`
//!
//! - déclencheur : `click` (à chaque appui, l'action s'inverse), `hover` (au survol, défaite en
//!   sortant), `scroll:<px>` (page défilée au-delà, défaite en revenant), `view` (élément à
//!   l'écran), `load` (au chargement) ;
//! - action : `toggle` (afficher ou masquer), `show`, `hide`, `class:<nom>` (classe ajoutée),
//!   `play` (lire ou mettre en pause une vidéo), `dismiss` (masquer et s'en souvenir : bandeau de
//!   consentement), `random:<ms>` (un enfant de l'élément visé, pris au hasard, affiché seul après
//!   le délai), `spin:<degrés>` (rotation ajoutée à chaque fois, plus un quart de tour au hasard),
//!   `sound:<adresse>|<adresse>…[~<volume %>]` (un son, pris au hasard s'il y en a plusieurs),
//!   `music:<adresse>|…[~<volume %>]` (une musique au hasard, jouée en boucle ; remplace la
//!   précédente) : sons et musique se coupent avec les interrupteurs `data-revel-switch` ;
//!   `more` (suite d'une liste à affichage progressif, `data-revel-more` : la liste n'avance plus
//!   au défilement, le déclencheur est masqué quand tout est montré) ; `copy` (adresse de la page
//!   copiée, classe `is-copied` sur l'élément visé pendant deux secondes : bouton « Copier le
//!   lien ») ; `share:<réseau>` (page partagée : `linkedin`, `x`, `facebook`, `whatsapp`, `email`,
//!   ou `native`, la feuille de partage du téléphone, sinon le lien copié) ;
//!   `overlay:<place>:<animation>:<options>:<fond>` (élément visé ouvert en surimpression, D-212 :
//!   `center` au centre de la page ou `next` à côté du déclencheur ; animation `fade`, `rise`,
//!   `scale` ou `none` ; options `outside` (fermé par un clic à côté) et `lock` (page figée),
//!   jointes par `+`, ou `-` ; fond `RRGGBB@<opacité %>` ou `none`), `close` (surimpression qui
//!   contient l'élément visé refermée) ;
//! - élément visé : `self`, `parent`, `next` (élément suivant), `body`, `.<classe>` (tous les
//!   éléments de la classe), `closest:.<classe>` (l'élément de la classe qui contient le
//!   déclencheur : la carte d'une liste de cartes semblables), `#<identifiant>`.
//!
//! Le script du site (`revel-render/src/actions.js`) les exécute.

/// Déclencheur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trigger {
    Click,
    Hover,
    Scroll(u32),
    View,
    Load,
}

/// Action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    Toggle,
    Show,
    Hide,
    Class(String),
    Play,
    Dismiss,
    /// Suite d'une liste à affichage progressif (bouton « Afficher plus »).
    More,
    /// Adresse de la page copiée (bouton « Copier le lien »).
    Copy,
    /// Page partagée sur un réseau (bouton « Partager », D-172) : nom du réseau ([`NETWORKS`]).
    Share(String),
    /// Un enfant au hasard affiché seul, après un délai (ms).
    Random(u32),
    /// Rotation ajoutée (degrés), plus 0 à 3 quarts de tour au hasard.
    Spin(u32),
    /// Son joué une fois (pris au hasard parmi les adresses).
    Sound(Audio),
    /// Musique jouée en boucle (prise au hasard parmi les adresses).
    Music(Audio),
    /// Élément visé ouvert en surimpression (D-212).
    Overlay(Overlay),
    /// Surimpression qui contient l'élément visé refermée (D-212).
    Close,
}

/// Place d'une surimpression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Au centre de la page (fenêtre, formulaire, image agrandie).
    Center,
    /// À côté du déclencheur (menu, info-bulle).
    Next,
}

/// Animations d'ouverture d'une surimpression.
pub const OVERLAY_ANIMS: &[&str] = &["fade", "rise", "scale", "none"];

/// Réglages d'une surimpression (D-212).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overlay {
    pub place: Place,
    /// Une de [`OVERLAY_ANIMS`].
    pub anim: String,
    /// Fermée par un clic à côté (Échap la ferme toujours).
    pub outside: bool,
    /// Page derrière figée (pas de défilement) tant qu'elle est ouverte.
    pub lock: bool,
    /// Fond posé sur la page : couleur (six chiffres hexadécimaux, sans `#`) et opacité (%).
    pub backdrop: Option<(String, u32)>,
}

impl Overlay {
    /// Réglages d'une surimpression au centre (fenêtre) ou à côté (menu).
    pub fn new(place: Place) -> Overlay {
        match place {
            Place::Center => Overlay {
                place,
                anim: "rise".into(),
                outside: true,
                lock: true,
                backdrop: Some(("000000".into(), 55)),
            },
            Place::Next => Overlay {
                place,
                anim: "fade".into(),
                outside: true,
                lock: false,
                backdrop: None,
            },
        }
    }

    fn write(&self) -> String {
        let place = match self.place {
            Place::Center => "center",
            Place::Next => "next",
        };
        let mut flags = Vec::new();
        if self.outside {
            flags.push("outside");
        }
        if self.lock {
            flags.push("lock");
        }
        let flags = if flags.is_empty() {
            "-".to_string()
        } else {
            flags.join("+")
        };
        let back = match &self.backdrop {
            Some((c, o)) => format!("{c}@{o}"),
            None => "none".into(),
        };
        format!("overlay:{place}:{}:{flags}:{back}", self.anim)
    }

    fn parse(v: &str) -> Option<Overlay> {
        // `overlay` seul : réglages d'une fenêtre au centre.
        if v.is_empty() {
            return Some(Overlay::new(Place::Center));
        }
        let mut p = v.split(':');
        let place = match p.next()? {
            "center" => Place::Center,
            "next" => Place::Next,
            _ => return None,
        };
        let mut o = Overlay::new(place);
        if let Some(a) = p.next() {
            if !OVERLAY_ANIMS.contains(&a) {
                return None;
            }
            o.anim = a.to_string();
        }
        if let Some(f) = p.next() {
            o.outside = false;
            o.lock = false;
            if f != "-" {
                for x in f.split('+') {
                    match x {
                        "outside" => o.outside = true,
                        "lock" => o.lock = true,
                        _ => return None,
                    }
                }
            }
        }
        if let Some(b) = p.next() {
            o.backdrop = if b == "none" {
                None
            } else {
                let (c, n) = b.split_once('@')?;
                let n = n.parse::<u32>().ok().filter(|n| *n <= 100)?;
                if c.len() != 6 || !c.chars().all(|x| x.is_ascii_hexdigit()) {
                    return None;
                }
                Some((c.to_ascii_lowercase(), n))
            };
        }
        if p.next().is_some() {
            return None;
        }
        Some(o)
    }
}

/// Réseaux de l'action « Partager » (D-172).
pub const NETWORKS: &[&str] = &["linkedin", "x", "facebook", "whatsapp", "email", "native"];

/// Sons d'une action : adresses (un fichier pris au hasard) et volume (%).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audio {
    pub urls: Vec<String>,
    pub volume: u32,
}

impl Audio {
    fn write(&self) -> String {
        let mut s = self
            .urls
            .iter()
            .map(|u| url_token(u))
            .collect::<Vec<_>>()
            .join("|");
        if self.volume != 100 {
            s.push_str(&format!("~{}", self.volume));
        }
        s
    }

    fn parse(v: &str) -> Option<Audio> {
        let (list, volume) = match v.rsplit_once('~') {
            Some((l, n)) => (l, n.parse::<u32>().ok().filter(|n| *n <= 100)?),
            None => (v, 100),
        };
        let urls: Vec<String> = list
            .split('|')
            .filter(|u| !u.is_empty())
            .map(|u| {
                u.replace("%20", " ")
                    .replace("%3B", ";")
                    .replace("%7C", "|")
                    .replace("%7E", "~")
            })
            .collect();
        // Liste vide : action choisie, fichier pas encore choisi (rien n'est joué).
        Some(Audio { urls, volume })
    }
}

/// Adresse écrite sans blanc ni séparateur (`;`, `|`, `~`) : encodés (`%20`…).
pub fn url_token(u: &str) -> String {
    let mut out = String::with_capacity(u.len());
    for c in u.trim().chars() {
        match c {
            ' ' => out.push_str("%20"),
            ';' => out.push_str("%3B"),
            '|' => out.push_str("%7C"),
            '~' => out.push_str("%7E"),
            c if c.is_whitespace() => out.push_str("%20"),
            c => out.push(c),
        }
    }
    out
}

/// Une interaction : déclencheur, action, élément visé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub trigger: Trigger,
    pub act: Act,
    pub target: String,
}

fn class_ok(c: &str) -> bool {
    !c.is_empty()
        && c.chars()
            .all(|x| x.is_alphanumeric() || x == '-' || x == '_')
}

/// Élément visé valide.
pub fn target_ok(t: &str) -> bool {
    matches!(t, "self" | "parent" | "next" | "body")
        || t.strip_prefix('.').is_some_and(class_ok)
        || t.strip_prefix("closest:.").is_some_and(class_ok)
        || t.strip_prefix('#').is_some_and(class_ok)
}

impl Rule {
    pub fn write(&self) -> String {
        let t = match &self.trigger {
            Trigger::Click => "click".to_string(),
            Trigger::Hover => "hover".to_string(),
            Trigger::Scroll(px) => format!("scroll:{px}"),
            Trigger::View => "view".to_string(),
            Trigger::Load => "load".to_string(),
        };
        let a = match &self.act {
            Act::Toggle => "toggle".to_string(),
            Act::Show => "show".to_string(),
            Act::Hide => "hide".to_string(),
            Act::Class(c) => format!("class:{c}"),
            Act::Play => "play".to_string(),
            Act::Dismiss => "dismiss".to_string(),
            Act::More => "more".to_string(),
            Act::Copy => "copy".to_string(),
            Act::Share(n) => format!("share:{n}"),
            Act::Random(ms) => format!("random:{ms}"),
            Act::Spin(deg) => format!("spin:{deg}"),
            Act::Sound(a) => format!("sound:{}", a.write()),
            Act::Music(a) => format!("music:{}", a.write()),
            Act::Overlay(o) => o.write(),
            Act::Close => "close".to_string(),
        };
        format!("{t} {a} {}", self.target)
    }

    pub fn parse(s: &str) -> Option<Rule> {
        let mut it = s.split_whitespace();
        let (t, a, target) = (it.next()?, it.next()?, it.next()?);
        if it.next().is_some() || !target_ok(target) {
            return None;
        }
        let trigger = match t {
            "click" => Trigger::Click,
            "hover" => Trigger::Hover,
            "view" => Trigger::View,
            "load" => Trigger::Load,
            t => Trigger::Scroll(t.strip_prefix("scroll:")?.parse().ok()?),
        };
        let act = match a {
            "toggle" => Act::Toggle,
            "show" => Act::Show,
            "hide" => Act::Hide,
            "play" => Act::Play,
            "dismiss" => Act::Dismiss,
            "more" => Act::More,
            "copy" => Act::Copy,
            "close" => Act::Close,
            "overlay" => Act::Overlay(Overlay::parse("")?),
            a if a.starts_with("overlay:") => Act::Overlay(Overlay::parse(&a[8..])?),
            a if a.starts_with("share:") => {
                let n = &a[6..];
                if !NETWORKS.contains(&n) {
                    return None;
                }
                Act::Share(n.to_string())
            }
            a if a.starts_with("random:") => Act::Random(a[7..].parse().ok()?),
            a if a.starts_with("spin:") => Act::Spin(a[5..].parse().ok()?),
            a if a.starts_with("sound:") => Act::Sound(Audio::parse(&a[6..])?),
            a if a.starts_with("music:") => Act::Music(Audio::parse(&a[6..])?),
            a => Act::Class(
                a.strip_prefix("class:")
                    .filter(|c| class_ok(c))?
                    .to_string(),
            ),
        };
        Some(Rule {
            trigger,
            act,
            target: target.to_string(),
        })
    }
}

/// Interactions d'un attribut ; `None` si une partie n'est pas reconnue (modifiable en texte).
pub fn parse(value: &str) -> Option<Vec<Rule>> {
    value
        .split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(Rule::parse)
        .collect()
}

/// Valeur de l'attribut ; vide : attribut retiré.
pub fn write(rules: &[Rule]) -> String {
    rules.iter().map(Rule::write).collect::<Vec<_>>().join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_retour() {
        let v = "click class:is-open #menu; scroll:80 class:is-solid self; hover play .video; load dismiss #consentement; click random:900 .mantras; click spin:540 .rosace";
        let r = parse(v).unwrap();
        assert_eq!(r.len(), 6);
        assert_eq!(r[4].act, Act::Random(900));
        assert_eq!(r[0].act, Act::Class("is-open".into()));
        assert_eq!(r[1].trigger, Trigger::Scroll(80));
        assert_eq!(write(&r), v);
        assert_eq!(parse("").unwrap(), vec![]);
        // Sons : adresses encodées, volume.
        let s = parse(
            "hover sound:/sfx/nav.wav~50 self; click music:/music/a%20b.mp3|/music/c.mp3 self",
        )
        .unwrap();
        assert_eq!(
            s[0].act,
            Act::Sound(Audio {
                urls: vec!["/sfx/nav.wav".into()],
                volume: 50
            })
        );
        let Act::Music(m) = &s[1].act else { panic!() };
        assert_eq!(m.urls.len(), 2);
        assert_eq!(m.volume, 100);
        let r = Rule {
            trigger: Trigger::Click,
            act: Act::Music(Audio {
                urls: vec!["/music/Full Moon.mp3".into()],
                volume: 40,
            }),
            target: "self".into(),
        };
        assert_eq!(r.write(), "click music:/music/Full%20Moon.mp3~40 self");
        let card = parse("click class:is-active closest:.carte").unwrap();
        assert_eq!(card[0].target, "closest:.carte");
        assert_eq!(write(&card), "click class:is-active closest:.carte");
        assert_eq!(parse(&r.write()).unwrap()[0], r);
        for bad in [
            "click",
            "click explode self",
            "tap toggle self",
            "click toggle a b",
            "click class: self",
            "click toggle #a.b",
            "click sound:/a.wav~150 self",
            "click class:is-active closest:card",
            "click class:is-active closest:.a.b",
            "click overlay:middle #a",
            "click overlay:center:spin #a",
            "click overlay:center:fade:outside+blur #a",
            "click overlay:center:fade:-:00000@40 #a",
            "click overlay:center:fade:-:000000@140 #a",
            "click overlay:center:fade:-:none:x #a",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn surimpression() {
        let r =
            parse("click overlay:center:rise:outside+lock:000000@55 #contact; click close self")
                .unwrap();
        assert_eq!(r[0].act, Act::Overlay(Overlay::new(Place::Center)));
        assert_eq!(r[1].act, Act::Close);
        assert_eq!(
            write(&r),
            "click overlay:center:rise:outside+lock:000000@55 #contact; click close self"
        );
        // Forme courte : réglages par défaut ; couleur écrite en minuscules.
        assert_eq!(
            parse("click overlay #a").unwrap()[0].act,
            Act::Overlay(Overlay::new(Place::Center))
        );
        let n = parse("hover overlay:next:scale:-:FFAA00@20 next").unwrap();
        let Act::Overlay(o) = &n[0].act else { panic!() };
        assert_eq!(o.place, Place::Next);
        assert!(!o.outside && !o.lock);
        assert_eq!(o.backdrop, Some(("ffaa00".into(), 20)));
        assert_eq!(write(&n), "hover overlay:next:scale:-:ffaa00@20 next");
        let m = Rule {
            trigger: Trigger::Click,
            act: Act::Overlay(Overlay::new(Place::Next)),
            target: "next".into(),
        };
        assert_eq!(m.write(), "click overlay:next:fade:outside:none next");
        assert_eq!(parse(&m.write()).unwrap()[0], m);
    }
}
