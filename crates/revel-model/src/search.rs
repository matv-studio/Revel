//! Outil « Search » (D-237, maquettes `2026-12-14/recherche-1` à `4` validées le 14/12/2026) :
//! recherche dans la page (comme Ctrl F), dans les pages du site (index écrit à la publication) ou
//! dans une liste du CMS de la page (contenus masqués pendant la frappe), boutons de filtres
//! associés, quatre allures. Réglages rangés en attributs de l'élément racine (règle D-223), lus et
//! écrits ici pour le rendu, le script, l'éditeur et l'interface.

/// Élément racine ; valeur : portée (`page`, `site`, `list`).
pub const ATTR: &str = "data-revel-search";
/// Portée Site : pages cherchées (absent : tout le site ; `collections:a,b` ; `path:/docs/`).
pub const PAGES: &str = "data-revel-search-pages";
/// Portée Site : contenu lu (`title,headings,text,description,alt`).
pub const CONTENT: &str = "data-revel-search-content";
/// Portée Liste : champs des contenus lus (`title,description` ; `content` : texte de la page).
pub const FIELDS: &str = "data-revel-search-fields";
/// Nombre de résultats montrés à la fois.
pub const MAX: &str = "data-revel-search-max";
/// Lettres tapées avant les premiers résultats.
pub const MIN: &str = "data-revel-search-min";
/// Options (`sections,excerpt,group,highlight,counts,counter,open`) ; absent : celles de la portée.
pub const OPTIONS: &str = "data-revel-search-options";
/// Raccourci : `k` (Ctrl K / ⌘K), `/` ; `none` : aucun.
pub const KEY: &str = "data-revel-search-key";
/// Mots gardés dans l'adresse : nom du paramètre (`q`) ; absent : non.
pub const PARAM: &str = "data-revel-search-param";
/// Portée Liste : nom qui relie l'outil à l'élément qui contient la liste (`SCOPE`).
pub const LIST: &str = "data-revel-search-list";
/// Élément qui contient la liste cherchée (valeur : celle de `LIST`).
pub const SCOPE: &str = "data-revel-search-scope";
/// Texte cherché d'un contenu de la liste (rendu par le filtre `search_text`).
pub const TEXT: &str = "data-revel-search-text";
/// Groupe de filtres associé (paramètre de `data-revel-filters`).
pub const FILTERS: &str = "data-revel-search-filters";
/// Portée Site : champ des pages dont viennent les boutons de filtres.
pub const FILTER_FIELD: &str = "data-revel-search-filter-field";
/// Mots et filtres : `or` (absent : les deux).
pub const COMBINE: &str = "data-revel-search-combine";
/// Portée Page : zone cherchée (`main`, `body`, ou `#identifiant`).
pub const AREA: &str = "data-revel-search-area";
/// Portée Page : correspondance (`case`, `words`, `accents` : accents distingués).
pub const MATCH: &str = "data-revel-search-match";
/// Allure : `field`, `line`, `pill`, `window`.
pub const LOOK: &str = "data-revel-search-look";
/// Couleurs (`mark:<couleur>;active:<couleur>`), couleurs du site (`var(--nom)`) admises.
pub const COLORS: &str = "data-revel-search-colors";
/// Mots cherchés dans le canevas de l'éditeur (aperçu des résultats).
pub const PREVIEW: &str = "data-revel-search-preview";
/// Élément laissé hors de l'index et de la recherche dans la page.
pub const SKIP: &str = "data-revel-search-skip";

/// Parties de l'outil (`data-revel-part`).
pub mod part {
    pub const OPEN: &str = "open";
    pub const PANEL: &str = "panel";
    pub const FIELD: &str = "field";
    pub const INPUT: &str = "input";
    pub const KEY: &str = "key";
    pub const COUNT: &str = "count";
    pub const PREV: &str = "prev";
    pub const NEXT: &str = "next";
    pub const RESULTS: &str = "results";
    pub const GROUP: &str = "group";
    pub const RESULT: &str = "result";
    pub const RESULT_TITLE: &str = "result-title";
    pub const RESULT_EXCERPT: &str = "result-excerpt";
    pub const SECTION: &str = "section";
    pub const EMPTY: &str = "empty";
}

/// Portée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scope {
    Page,
    #[default]
    Site,
    List,
}

impl Scope {
    pub fn parse(v: &str) -> Option<Scope> {
        match v.trim() {
            "page" => Some(Scope::Page),
            "site" => Some(Scope::Site),
            "list" => Some(Scope::List),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Scope::Page => "page",
            Scope::Site => "site",
            Scope::List => "list",
        }
    }
}

/// Allure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Look {
    #[default]
    Field,
    Line,
    Pill,
    Window,
}

impl Look {
    pub const ALL: [Look; 4] = [Look::Field, Look::Line, Look::Pill, Look::Window];
    pub fn parse(v: &str) -> Look {
        match v.trim() {
            "line" => Look::Line,
            "pill" => Look::Pill,
            "window" => Look::Window,
            _ => Look::Field,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Look::Field => "field",
            Look::Line => "line",
            Look::Pill => "pill",
            Look::Window => "window",
        }
    }
}

/// Pages cherchées (portée Site).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Pages {
    #[default]
    All,
    /// Contenus de ces collections.
    Collections(Vec<String>),
    /// Pages dont l'adresse commence ainsi (`/docs/`).
    Path(String),
}

impl Pages {
    pub fn parse(v: Option<&str>) -> Pages {
        let v = v.unwrap_or("").trim();
        if let Some(c) = v.strip_prefix("collections:") {
            let ids: Vec<String> = c
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            if !ids.is_empty() {
                return Pages::Collections(ids);
            }
        } else if let Some(p) = v.strip_prefix("path:") {
            let p = p.trim();
            if p.starts_with('/') {
                return Pages::Path(p.to_string());
            }
        }
        Pages::All
    }
    pub fn write(&self) -> Option<String> {
        match self {
            Pages::All => None,
            Pages::Collections(c) => Some(format!("collections:{}", c.join(","))),
            Pages::Path(p) => Some(format!("path:{p}")),
        }
    }
}

/// Contenu lu dans les pages (portée Site).
pub const CONTENT_KEYS: [&str; 5] = ["title", "headings", "text", "description", "alt"];
/// Options (cases à cocher du panneau).
pub const OPTION_KEYS: [&str; 7] = [
    "sections",
    "excerpt",
    "group",
    "highlight",
    "counts",
    "counter",
    "open",
];

/// Réglages de l'outil, lus sur l'élément racine.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    pub scope: Scope,
    pub pages: Pages,
    pub content: Vec<String>,
    pub fields: Vec<String>,
    pub max: u32,
    pub min: u32,
    pub options: Vec<String>,
    /// `k`, `/` ou vide (aucun).
    pub key: String,
    pub param: Option<String>,
    pub list: Option<String>,
    pub filters: Option<String>,
    pub filter_field: Option<String>,
    pub or: bool,
    pub area: String,
    pub case: bool,
    pub words: bool,
    pub accents: bool,
    pub look: Look,
    pub mark: Option<String>,
    pub active: Option<String>,
    pub preview: Option<String>,
}

/// Options d'une portée quand l'attribut est absent.
pub fn default_options(scope: Scope) -> &'static [&'static str] {
    match scope {
        Scope::Site => &["sections", "excerpt"],
        Scope::List => &["highlight", "counts"],
        Scope::Page => &["counter", "open"],
    }
}

fn list(v: Option<&str>) -> Option<Vec<String>> {
    v.map(|v| {
        v.split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect()
    })
}

/// Couleur écrite sans caractère qui casserait l'attribut ou la feuille de style (comme le
/// lecteur vidéo, D-230).
pub fn color_ok(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 64
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || "#(),.% -".contains(c))
}

impl Search {
    /// Réglages d'une portée, tous par défaut.
    pub fn new(scope: Scope) -> Search {
        Search {
            scope,
            pages: Pages::All,
            content: vec![
                "title".into(),
                "headings".into(),
                "text".into(),
                "description".into(),
            ],
            fields: vec!["title".into(), "description".into()],
            max: 8,
            min: if scope == Scope::Site { 2 } else { 1 },
            options: default_options(scope)
                .iter()
                .map(|s| s.to_string())
                .collect(),
            key: if scope == Scope::List { "/" } else { "k" }.into(),
            param: (scope != Scope::Page).then(|| "q".to_string()),
            list: None,
            filters: None,
            filter_field: None,
            or: false,
            area: "main".into(),
            case: false,
            words: false,
            accents: false,
            look: if scope == Scope::Page {
                Look::Line
            } else {
                Look::Field
            },
            mark: None,
            active: None,
            preview: None,
        }
    }

    /// Réglages lus sur l'élément (`get` : valeur d'un attribut ; `Some("")` pour un attribut
    /// sans valeur). `None` : pas un outil Search.
    pub fn read(get: &dyn Fn(&str) -> Option<String>) -> Option<Search> {
        let scope = Scope::parse(&get(ATTR)?)?;
        let mut s = Search::new(scope);
        s.pages = Pages::parse(get(PAGES).as_deref());
        if let Some(c) = list(get(CONTENT).as_deref()) {
            s.content = c
                .into_iter()
                .filter(|c| CONTENT_KEYS.contains(&c.as_str()))
                .collect();
        }
        if let Some(f) = list(get(FIELDS).as_deref()) {
            s.fields = f
                .into_iter()
                .filter(|f| crate::valid_prop_name(f))
                .collect();
        }
        if let Some(n) = get(MAX).and_then(|v| v.trim().parse::<u32>().ok()) {
            s.max = n.clamp(1, 50);
        }
        if let Some(n) = get(MIN).and_then(|v| v.trim().parse::<u32>().ok()) {
            s.min = n.clamp(1, 4);
        }
        if let Some(o) = list(get(OPTIONS).as_deref()) {
            s.options = o
                .into_iter()
                .filter(|o| OPTION_KEYS.contains(&o.as_str()))
                .collect();
        }
        if let Some(k) = get(KEY) {
            s.key = match k.trim() {
                "k" => "k",
                "/" => "/",
                _ => "",
            }
            .into();
        }
        s.param = match get(PARAM) {
            Some(p) => Some(p.trim().to_string()).filter(|p| crate::valid_prop_name(p)),
            None => None,
        };
        s.list = get(LIST).filter(|v| !v.trim().is_empty());
        s.filters = get(FILTERS).filter(|v| !v.trim().is_empty());
        s.filter_field = get(FILTER_FIELD).filter(|v| crate::valid_prop_name(v.trim()));
        s.or = get(COMBINE).is_some_and(|v| v.trim() == "or");
        if let Some(a) = get(AREA) {
            let a = a.trim();
            if a == "body"
                || a == "main"
                || (a.starts_with('#') && a.len() > 1 && crate::valid_prop_name(&a[1..]))
            {
                s.area = a.to_string();
            }
        }
        if let Some(m) = list(get(MATCH).as_deref()) {
            s.case = m.iter().any(|x| x == "case");
            s.words = m.iter().any(|x| x == "words");
            s.accents = m.iter().any(|x| x == "accents");
        }
        if let Some(l) = get(LOOK) {
            s.look = Look::parse(&l);
        }
        for part in get(COLORS).unwrap_or_default().split(';') {
            if let Some((k, v)) = part.split_once(':') {
                let v = v.trim();
                if !color_ok(v) {
                    continue;
                }
                match k.trim() {
                    "mark" => s.mark = Some(v.into()),
                    "active" => s.active = Some(v.into()),
                    _ => {}
                }
            }
        }
        s.preview = get(PREVIEW).filter(|v| !v.trim().is_empty());
        Some(s)
    }

    pub fn has(&self, option: &str) -> bool {
        self.options.iter().any(|o| o == option)
    }

    /// Attributs à écrire (`None` : à retirer), dans l'ordre ; valeurs par défaut de la portée
    /// non écrites, pour un élément lisible.
    pub fn attrs(&self) -> Vec<(&'static str, Option<String>)> {
        let d = Search::new(self.scope);
        let join = |v: &[String]| v.join(",");
        let differs = |a: &[String], b: &[String]| {
            let mut a = a.to_vec();
            let mut b = b.to_vec();
            a.sort();
            b.sort();
            a != b
        };
        let colors: Vec<String> = [("mark", &self.mark), ("active", &self.active)]
            .into_iter()
            .filter_map(|(k, v)| v.as_ref().map(|v| format!("{k}:{v}")))
            .collect();
        let site = self.scope == Scope::Site;
        let listed = self.scope == Scope::List;
        let page = self.scope == Scope::Page;
        let mut m = Vec::new();
        if page {
            if self.case {
                m.push("case");
            }
            if self.words {
                m.push("words");
            }
            if self.accents {
                m.push("accents");
            }
        }
        vec![
            (ATTR, Some(self.scope.as_str().to_string())),
            (PAGES, site.then(|| self.pages.write()).flatten()),
            (
                CONTENT,
                (site && differs(&self.content, &d.content)).then(|| join(&self.content)),
            ),
            (
                FIELDS,
                (listed && differs(&self.fields, &d.fields)).then(|| join(&self.fields)),
            ),
            (
                MAX,
                (site && self.max != d.max).then(|| self.max.to_string()),
            ),
            (MIN, (self.min != d.min).then(|| self.min.to_string())),
            (
                OPTIONS,
                differs(&self.options, &d.options).then(|| join(&self.options)),
            ),
            (
                KEY,
                (self.key != d.key).then(|| {
                    if self.key.is_empty() {
                        "none".to_string()
                    } else {
                        self.key.clone()
                    }
                }),
            ),
            (PARAM, (!page).then(|| self.param.clone()).flatten()),
            (LIST, listed.then(|| self.list.clone()).flatten()),
            (FILTERS, (!page).then(|| self.filters.clone()).flatten()),
            (
                FILTER_FIELD,
                site.then(|| self.filter_field.clone()).flatten(),
            ),
            (COMBINE, (listed && self.or).then(|| "or".to_string())),
            (
                AREA,
                (page && self.area != d.area).then(|| self.area.clone()),
            ),
            (MATCH, (!m.is_empty()).then(|| m.join(","))),
            (
                LOOK,
                (self.look != d.look).then(|| self.look.as_str().to_string()),
            ),
            (COLORS, (!colors.is_empty()).then(|| colors.join(";"))),
            (PREVIEW, self.preview.clone()),
        ]
    }

    /// Variables CSS de l'élément (couleurs de surlignage et du résultat actif).
    pub fn css_vars(&self) -> String {
        let mut out = String::new();
        if let Some(m) = &self.mark {
            out.push_str(&format!("--rv-search-mark:{m};"));
        }
        if let Some(a) = &self.active {
            out.push_str(&format!("--rv-search-active:{a};"));
        }
        out
    }
}

/// Texte simplifié pour la comparaison : minuscules, accents retirés (sauf `accents`), espaces
/// réunis. Même règle que le script du site.
pub fn fold(text: &str, accents: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            if !space && !out.is_empty() {
                out.push(' ');
            }
            space = true;
            continue;
        }
        space = false;
        for l in c.to_lowercase() {
            match (!accents).then(|| strip_accent(l)).flatten() {
                Some(plain) => out.push_str(plain),
                None => out.push(l),
            }
        }
    }
    out.trim_end().to_string()
}

fn strip_accent(c: char) -> Option<&'static str> {
    Some(match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => "a",
        'æ' => "ae",
        'ç' | 'ć' | 'č' => "c",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => "e",
        'ì' | 'í' | 'î' | 'ï' | 'ī' => "i",
        'ñ' | 'ń' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => "o",
        'œ' => "oe",
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' => "u",
        'ý' | 'ÿ' => "y",
        'ß' => "ss",
        'ł' => "l",
        'ś' | 'š' => "s",
        'ź' | 'ż' | 'ž' => "z",
        'ř' => "r",
        'ť' => "t",
        'ď' => "d",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn read(pairs: &[(&str, &str)]) -> Option<Search> {
        let m: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Search::read(&|k: &str| m.get(k).cloned())
    }

    #[test]
    fn portees_et_valeurs_par_defaut() {
        let s = read(&[(ATTR, "site")]).unwrap();
        assert_eq!(s.scope, Scope::Site);
        assert_eq!(s.max, 8);
        assert!(s.has("sections") && s.has("excerpt") && !s.has("group"));
        assert_eq!(s.key, "k");
        assert_eq!(s.param.as_deref(), None);
        assert_eq!(s.attrs()[0], (ATTR, Some("site".into())));
        assert!(s.attrs().iter().skip(1).all(|(_, v)| v.is_none()));
        let l = read(&[(ATTR, "list"), (LIST, "guides")]).unwrap();
        assert_eq!(l.key, "/");
        assert!(l.has("highlight") && l.has("counts"));
        let p = read(&[(ATTR, "page")]).unwrap();
        assert_eq!((p.look, p.area.as_str()), (Look::Line, "main"));
        assert!(read(&[(ATTR, "ailleurs")]).is_none());
        assert!(read(&[]).is_none());
    }

    #[test]
    fn relu_a_l_identique() {
        let s = read(&[
            (ATTR, "site"),
            (PAGES, "collections:docs,blog"),
            (CONTENT, "title,text"),
            (MAX, "12"),
            (MIN, "3"),
            (OPTIONS, "sections,group"),
            (KEY, "none"),
            (PARAM, "q"),
            (FILTERS, "section"),
            (FILTER_FIELD, "section"),
            (LOOK, "window"),
            (COLORS, "mark:var(--accent);active:#f8fafc"),
            (PREVIEW, "deploy"),
        ])
        .unwrap();
        assert_eq!(
            s.pages,
            Pages::Collections(vec!["docs".into(), "blog".into()])
        );
        assert_eq!(s.key, "");
        assert_eq!(s.look, Look::Window);
        assert_eq!(s.mark.as_deref(), Some("var(--accent)"));
        let written: HashMap<&str, String> = s
            .attrs()
            .into_iter()
            .filter_map(|(k, v)| v.map(|v| (k, v)))
            .collect();
        assert_eq!(written[PAGES], "collections:docs,blog");
        assert_eq!(written[KEY], "none");
        assert_eq!(written[COLORS], "mark:var(--accent);active:#f8fafc");
        assert_eq!(
            read(
                &written
                    .iter()
                    .map(|(k, v)| (*k, v.as_str()))
                    .collect::<Vec<_>>()
            )
            .unwrap(),
            s
        );
        assert_eq!(
            s.css_vars(),
            "--rv-search-mark:var(--accent);--rv-search-active:#f8fafc;"
        );
    }

    #[test]
    fn valeurs_refusees() {
        let s = read(&[
            (ATTR, "page"),
            (AREA, "#a b"),
            (MAX, "500"),
            (COLORS, "mark:red}body{x:1"),
            (OPTIONS, "counter,nimporte"),
        ])
        .unwrap();
        assert_eq!(s.area, "main");
        assert_eq!(s.mark, None);
        assert_eq!(s.options, vec!["counter".to_string()]);
        let s = read(&[(ATTR, "site"), (MAX, "500"), (PAGES, "path:docs")]).unwrap();
        assert_eq!((s.max, s.pages), (50, Pages::All));
    }

    #[test]
    fn texte_replie() {
        assert_eq!(
            fold("  Déploiement  ÉTÉ\n à Noël ", false),
            "deploiement ete a noel"
        );
        assert_eq!(fold("Été", true), "été");
        assert_eq!(fold("Straße Œuvre", false), "strasse oeuvre");
    }
}
