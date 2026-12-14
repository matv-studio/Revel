//! Espace de travail modulable (D-21), sur le modèle des panneaux d'After Effects : chaque panneau
//! (calques, styles…) se déplace par son onglet vers une colonne, un groupe (en onglet ou au-dessus,
//! au-dessous d'un autre) ou une fenêtre flottante ; colonnes et groupes se redimensionnent ; un
//! panneau se ferme et se rouvre depuis le menu « Panneaux » ; Ctrl+\ masque tous les panneaux.
//! La disposition est gardée d'une session à l'autre. Le canevas reste au centre.

use crate::{Ui, icons};
use leptos::ev;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;

/// Panneaux de l'éditeur.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PanelId {
    Pages,
    Layers,
    Variables,
    Cms,
    Insert,
    Components,
    /// Ressources (D-209) : composants, médias et styles du site en trois vues ; médias seuls
    /// quand les ressources sont en panneaux séparés.
    Assets,
    /// Styles du site (styles de texte, couleurs) : panneau séparé des ressources (D-209).
    SiteStyles,
    /// Classes du site (D-113).
    Classes,
    Styles,
    /// Ancien onglet Réglages, fondu dans Styles : gardé pour relire les dispositions
    /// enregistrées, retiré à la lecture.
    Settings,
    Interactions,
}

impl PanelId {
    /// Panneaux avancés (code des gabarits, classes) : section à part du menu (D-211).
    pub fn advanced(self) -> bool {
        matches!(self, PanelId::Variables | PanelId::Classes)
    }

    /// Info-bulle du panneau dans le menu des panneaux.
    pub fn help(self) -> Option<&'static str> {
        match self {
            PanelId::Variables => Some("panel-variables-help"),
            _ => None,
        }
    }

    pub const ALL: [PanelId; 11] = [
        PanelId::Pages,
        PanelId::Layers,
        PanelId::Variables,
        PanelId::Cms,
        PanelId::Insert,
        PanelId::Components,
        PanelId::Assets,
        PanelId::SiteStyles,
        PanelId::Classes,
        PanelId::Styles,
        PanelId::Interactions,
    ];

    /// Clé de traduction du nom.
    pub fn key(self) -> &'static str {
        match self {
            PanelId::Pages => "panel-pages",
            PanelId::Layers => "layers-title",
            PanelId::Variables => "panel-variables",
            PanelId::Cms => "panel-cms",
            PanelId::Insert => "insert-title",
            PanelId::Components => "panel-components",
            PanelId::Assets => "panel-assets",
            PanelId::SiteStyles => "panel-site-styles",
            PanelId::Classes => "panel-classes",
            PanelId::Styles => "styles-title",
            PanelId::Settings => "inspector-settings",
            PanelId::Interactions => "panel-interactions",
        }
    }

    /// Nom technique (attribut `data-panel`, essais).
    pub fn name(self) -> &'static str {
        match self {
            PanelId::Pages => "pages",
            PanelId::Layers => "layers",
            PanelId::Variables => "variables",
            PanelId::Cms => "cms",
            PanelId::Insert => "insert",
            PanelId::Components => "components",
            PanelId::Assets => "assets",
            PanelId::SiteStyles => "site-styles",
            PanelId::Classes => "classes",
            PanelId::Styles => "styles",
            PanelId::Settings => "settings",
            PanelId::Interactions => "interactions",
        }
    }

    /// Panneau qui n'existe qu'avec les ressources en panneaux séparés (D-209).
    pub fn individual(self) -> bool {
        matches!(self, PanelId::Components | PanelId::SiteStyles)
    }

    /// Côté où le panneau revient quand on le rouvre.
    fn home(self) -> Side {
        match self {
            PanelId::Styles | PanelId::Settings | PanelId::Interactions => Side::Right,
            _ => Side::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    Left,
    Right,
}

fn one() -> f64 {
    1.0
}

/// Groupe d'onglets.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Group {
    pub id: u32,
    pub tabs: Vec<PanelId>,
    pub active: PanelId,
    /// Part de la hauteur de la colonne (poids).
    #[serde(default = "one")]
    pub size: f64,
}

/// Fenêtre flottante (position et taille en pixels dans l'espace de travail).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Float {
    pub group: Group,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Disposition de l'espace de travail.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Layout {
    pub left: Vec<Group>,
    pub right: Vec<Group>,
    pub left_w: f64,
    pub right_w: f64,
    #[serde(default)]
    pub floats: Vec<Float>,
    /// Panneaux fermés.
    #[serde(default)]
    pub closed: Vec<PanelId>,
    /// Tous les panneaux masqués (Ctrl+\).
    #[serde(default)]
    pub hidden: bool,
    /// Colonne repliée par sa languette (fenêtre étroite : panneaux au-dessus du canevas).
    #[serde(default)]
    pub fold_left: bool,
    #[serde(default)]
    pub fold_right: bool,
    #[serde(default)]
    pub next: u32,
    /// Révision de la disposition par défaut appliquée (mises à jour des panneaux fermés).
    #[serde(default)]
    pub revision: u32,
    /// Ressources en trois panneaux (Composants, Ressources, Styles) au lieu d'un panneau
    /// Ressources à trois vues (D-209).
    #[serde(default)]
    pub individual_assets: bool,
    /// Largeurs retenues par état d'une colonne (D-239) : panneaux montrés
    /// (`"right:styles"`, `"left:layers+pages"`) ou volet ouvert par-dessus
    /// (`"left:page-settings"`). Un état sans largeur retenue garde celle de la colonne.
    #[serde(default)]
    pub widths: std::collections::BTreeMap<String, f64>,
    /// Taille retenue de la fenêtre flottante de chaque panneau (D-239).
    #[serde(default)]
    pub float_sizes: std::collections::BTreeMap<String, (f64, f64)>,
}

/// Révision actuelle : 1 = panneaux CMS et Variables fermés par défaut (0.5, la vue CMS
/// remplace le panneau CMS) ; 2 = ressources en onglets séparés par défaut (1.0.1, D-221).
const REVISION: u32 = 2;

/// Emplacement de dépôt d'un onglet.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drop {
    /// Dans un groupe, à la position `index` des onglets.
    Join { group: u32, index: usize },
    /// Nouveau groupe au-dessus (`after: false`) ou au-dessous d'un groupe.
    Split { group: u32, after: bool },
    /// Nouveau groupe en bas d'une colonne.
    Column { side: Side },
    /// Fenêtre flottante.
    Float { x: f64, y: f64 },
}

pub const MIN_COL: f64 = 200.0;
pub const MAX_COL: f64 = 520.0;
/// Largeur de la colonne de gauche avec les ressources séparées (D-209).
const INDIVIDUAL_W: f64 = 312.0;

impl Default for Layout {
    /// Disposition par défaut : pages et ressources au-dessus des calques (comme Framer),
    /// CMS entre calques et ajouter ; styles, réglages, interactions et classes à droite.
    fn default() -> Self {
        Self {
            left: vec![
                // Ressources séparées par défaut (D-221) : Composants avant les médias, Styles
                // du site après, comme `set_individual(true)`.
                Group {
                    id: 1,
                    tabs: vec![
                        PanelId::Pages,
                        PanelId::Components,
                        PanelId::Assets,
                        PanelId::SiteStyles,
                    ],
                    active: PanelId::Pages,
                    size: 0.32,
                },
                Group {
                    id: 2,
                    tabs: vec![PanelId::Layers, PanelId::Insert],
                    active: PanelId::Layers,
                    size: 0.68,
                },
            ],
            right: vec![Group {
                id: 3,
                tabs: vec![PanelId::Styles, PanelId::Interactions, PanelId::Classes],
                active: PanelId::Styles,
                size: 1.0,
            }],
            left_w: INDIVIDUAL_W,
            right_w: 284.0,
            floats: Vec::new(),
            // Fermés par défaut (menu « Panneaux ») : contenus des collections (vue CMS et
            // panneau Pages), variables des gabarits (logique du code importé).
            closed: vec![PanelId::Cms, PanelId::Variables],
            hidden: false,
            fold_left: false,
            fold_right: false,
            next: 4,
            revision: REVISION,
            individual_assets: true,
            widths: Default::default(),
            float_sizes: Default::default(),
        }
    }
}

/// Taille par défaut d'une fenêtre flottante.
pub const FLOAT_SIZE: (f64, f64) = (300.0, 420.0);
/// États retenus au plus (au-delà, les premiers dans l’ordre des clés sont oubliés).
const MAX_STATES: usize = 48;

impl Side {
    fn key(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
        }
    }
}

impl Layout {
    fn column_mut(&mut self, side: Side) -> &mut Vec<Group> {
        match side {
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
        }
    }

    /// Tous les groupes (colonnes et fenêtres).
    pub fn groups(&self) -> impl Iterator<Item = &Group> {
        self.left
            .iter()
            .chain(self.right.iter())
            .chain(self.floats.iter().map(|f| &f.group))
    }

    fn groups_mut(&mut self) -> impl Iterator<Item = &mut Group> {
        self.left
            .iter_mut()
            .chain(self.right.iter_mut())
            .chain(self.floats.iter_mut().map(|f| &mut f.group))
    }

    pub fn group(&self, id: u32) -> Option<&Group> {
        self.groups().find(|g| g.id == id)
    }

    /// Groupe qui contient un panneau.
    pub fn group_of(&self, p: PanelId) -> Option<u32> {
        self.groups().find(|g| g.tabs.contains(&p)).map(|g| g.id)
    }

    /// Colonne d'un groupe (`None` : fenêtre flottante).
    fn side_of(&self, id: u32) -> Option<Side> {
        if self.left.iter().any(|g| g.id == id) {
            Some(Side::Left)
        } else if self.right.iter().any(|g| g.id == id) {
            Some(Side::Right)
        } else {
            None
        }
    }

    fn new_group(&mut self, p: PanelId, size: f64) -> Group {
        self.next = self
            .next
            .max(self.groups().map(|g| g.id).max().unwrap_or(0) + 1);
        let id = self.next;
        self.next += 1;
        Group {
            id,
            tabs: vec![p],
            active: p,
            size,
        }
    }

    /// Retire un panneau de son groupe (groupes et fenêtres vides supprimés).
    pub fn take(&mut self, p: PanelId) {
        for g in self.groups_mut() {
            if let Some(i) = g.tabs.iter().position(|t| *t == p) {
                g.tabs.remove(i);
                if g.active == p
                    && let Some(n) = g.tabs.get(i.min(g.tabs.len().saturating_sub(1)))
                {
                    g.active = *n;
                }
            }
        }
        self.left.retain(|g| !g.tabs.is_empty());
        self.right.retain(|g| !g.tabs.is_empty());
        self.floats.retain(|f| !f.group.tabs.is_empty());
        self.fill();
    }

    /// Groupes d'une colonne : parts de hauteur ramenées à une moyenne de 1, pour que la colonne
    /// reste remplie quand un groupe la quitte (un seul groupe : toute la hauteur).
    fn fill(&mut self) {
        for col in [&mut self.left, &mut self.right] {
            let sum: f64 = col.iter().map(|g| g.size.max(0.05)).sum();
            let n = col.len() as f64;
            if n > 0.0 && (sum - n).abs() > 1e-6 {
                for g in col.iter_mut() {
                    g.size = g.size.max(0.05) * n / sum;
                }
            }
        }
    }

    /// Place un panneau ; `false` si le dépôt ne change rien.
    pub fn put(&mut self, p: PanelId, d: Drop) -> bool {
        let src = self.group_of(p);
        // Seul onglet d'un groupe déposé sur ce même groupe : rien à faire.
        let alone = src
            .and_then(|id| self.group(id))
            .is_some_and(|g| g.tabs.len() == 1);
        match d {
            Drop::Join { group, .. } | Drop::Split { group, .. } if alone && Some(group) == src => {
                return false;
            }
            _ => {}
        }
        // Position voulue dans le groupe, corrigée si l'onglet vient du même groupe, avant.
        let d = match d {
            Drop::Join { group, index } if Some(group) == src => {
                let from = self
                    .group(group)
                    .and_then(|g| g.tabs.iter().position(|t| *t == p))
                    .unwrap_or(0);
                Drop::Join {
                    group,
                    index: if from < index { index - 1 } else { index },
                }
            }
            d => d,
        };
        self.take(p);
        self.closed.retain(|c| *c != p);
        match d {
            Drop::Join { group, index } => {
                if self.group(group).is_none() {
                    return self.put(p, Drop::Column { side: p.home() });
                }
                if let Some(g) = self.groups_mut().find(|g| g.id == group) {
                    g.tabs.insert(index.min(g.tabs.len()), p);
                    g.active = p;
                }
            }
            Drop::Split { group, after } => match self.side_of(group) {
                Some(side) => {
                    let col = self.column_mut(side);
                    let i = col.iter().position(|g| g.id == group).unwrap_or(0);
                    let half = col[i].size / 2.0;
                    col[i].size = half;
                    let g = self.new_group(p, half);
                    self.column_mut(side)
                        .insert(if after { i + 1 } else { i }, g);
                }
                // Fenêtre flottante : rejoint ses onglets.
                None => {
                    if self.group(group).is_none() {
                        return self.put(p, Drop::Column { side: p.home() });
                    }
                    if let Some(g) = self.groups_mut().find(|g| g.id == group) {
                        g.tabs.push(p);
                        g.active = p;
                    }
                }
            },
            Drop::Column { side } => {
                let size = {
                    let col = self.column_mut(side);
                    if col.is_empty() {
                        1.0
                    } else {
                        col.iter().map(|g| g.size).sum::<f64>() / col.len() as f64
                    }
                };
                let g = self.new_group(p, size);
                self.column_mut(side).push(g);
            }
            Drop::Float { x, y } => {
                let g = self.new_group(p, 1.0);
                let (w, h) = self.float_size(p);
                self.floats.push(Float {
                    group: g,
                    x: x.max(0.0),
                    y: y.max(0.0),
                    w,
                    h,
                });
            }
        }
        true
    }

    pub fn activate(&mut self, p: PanelId) {
        for g in self.groups_mut() {
            if g.tabs.contains(&p) {
                g.active = p;
            }
        }
    }

    /// Ferme un panneau (il se rouvre depuis le menu « Panneaux »).
    pub fn close(&mut self, p: PanelId) {
        self.take(p);
        if !self.closed.contains(&p) {
            self.closed.push(p);
        }
    }

    /// Ressources en trois panneaux séparés (`true`) ou en un panneau à trois vues (D-209).
    /// Largeur par défaut d'une colonne : celle de la disposition par défaut ; colonne de gauche
    /// avec les ressources en un seul panneau : celle de droite.
    pub fn default_width(&self, side: Side) -> f64 {
        let d = Layout::default();
        match side {
            Side::Left if self.individual_assets => d.left_w,
            _ => d.right_w,
        }
    }

    /// État d'une colonne (D-239) : volet ouvert par-dessus (`overlay`), sinon panneaux montrés
    /// (onglets actifs de ses groupes, dans l'ordre alphabétique).
    pub fn state_key(&self, side: Side, overlay: Option<&str>) -> String {
        match overlay {
            Some(o) => format!("{}:{o}", side.key()),
            None => {
                let col = match side {
                    Side::Left => &self.left,
                    Side::Right => &self.right,
                };
                let mut tabs: Vec<&str> = col.iter().map(|g| g.active.name()).collect();
                tabs.sort_unstable();
                format!("{}:{}", side.key(), tabs.join("+"))
            }
        }
    }

    /// Largeur de la colonne dans son état : celle retenue pour cet état, sinon la dernière réglée.
    pub fn width_of(&self, side: Side, overlay: Option<&str>) -> f64 {
        let base = match side {
            Side::Left => self.left_w,
            Side::Right => self.right_w,
        };
        self.widths
            .get(&self.state_key(side, overlay))
            .copied()
            .unwrap_or(base)
            .clamp(MIN_COL, MAX_COL)
    }

    /// Largeur réglée à la poignée : retenue pour l'état ; sans volet, aussi largeur de la colonne
    /// (reprise par les états qui n'ont pas la leur).
    pub fn set_width(&mut self, side: Side, overlay: Option<&str>, w: f64) {
        let w = w.clamp(MIN_COL, MAX_COL);
        let key = self.state_key(side, overlay);
        self.widths.remove(&key);
        self.widths.insert(key, w);
        if overlay.is_none() {
            match side {
                Side::Left => self.left_w = w,
                Side::Right => self.right_w = w,
            }
        }
        while self.widths.len() > MAX_STATES {
            let Some(k) = self.widths.keys().next().cloned() else {
                break;
            };
            self.widths.remove(&k);
        }
    }

    /// Double-clic sur la poignée : largeur par défaut de la colonne pour l'état montré.
    pub fn reset_width(&mut self, side: Side, overlay: Option<&str>) {
        let d = self.default_width(side);
        self.set_width(side, overlay, d);
    }

    /// Taille de la fenêtre flottante d'un panneau : retenue, sinon par défaut.
    pub fn float_size(&self, p: PanelId) -> (f64, f64) {
        self.float_sizes
            .get(p.name())
            .copied()
            .unwrap_or(FLOAT_SIZE)
    }

    /// Fenêtre flottante redimensionnée : taille retenue pour son panneau montré.
    pub fn set_float_size(&mut self, id: u32, w: f64, h: f64) {
        let (w, h) = (w.max(220.0), h.max(160.0));
        if let Some(f) = self.floats.iter_mut().find(|f| f.group.id == id) {
            f.w = w;
            f.h = h;
            let k = f.group.active.name().to_string();
            self.float_sizes.insert(k, (w, h));
        }
    }

    /// Double-clic sur la poignée d'une fenêtre : taille par défaut, oubliée pour son panneau.
    pub fn reset_float_size(&mut self, id: u32) {
        if let Some(f) = self.floats.iter_mut().find(|f| f.group.id == id) {
            (f.w, f.h) = FLOAT_SIZE;
            self.float_sizes.remove(f.group.active.name());
        }
    }

    /// Hauteurs par défaut du groupe `id` et de celui qui le précède (double-clic sur la poignée
    /// entre eux) : parts de la disposition par défaut quand la colonne a les mêmes groupes
    /// (mêmes onglets, même ordre), moitié-moitié sinon ; les autres groupes ne bougent pas.
    pub fn reset_split(&mut self, side: Side, id: u32) {
        let d = Layout::default();
        let def = match side {
            Side::Left => d.left,
            Side::Right => d.right,
        };
        let col = self.column_mut(side);
        let Some(i) = col.iter().position(|g| g.id == id).filter(|i| *i > 0) else {
            return;
        };
        let same = col.len() == def.len()
            && col.iter().zip(&def).all(|(a, b)| {
                let mut x = a.tabs.clone();
                let mut y = b.tabs.clone();
                x.sort_by_key(|p| format!("{p:?}"));
                y.sort_by_key(|p| format!("{p:?}"));
                x == y
            });
        let (dp, dc) = if same {
            (def[i - 1].size, def[i].size)
        } else {
            (1.0, 1.0)
        };
        let weight = col[i - 1].size + col[i].size;
        col[i - 1].size = weight * dp / (dp + dc);
        col[i].size = weight * dc / (dp + dc);
    }

    /// Séparés : Composants avant Ressources et Styles après, dans le groupe des ressources.
    pub fn set_individual(&mut self, on: bool) {
        if self.individual_assets == on {
            return;
        }
        self.individual_assets = on;
        // Quatre onglets en haut à gauche (Pages, Composants, Ressources, Styles) : colonne assez
        // large pour les montrer tous.
        if on {
            self.left_w = self.left_w.clamp(INDIVIDUAL_W, MAX_COL);
        }
        let shown: Vec<(u32, PanelId)> = self.groups().map(|g| (g.id, g.active)).collect();
        for p in [PanelId::Components, PanelId::SiteStyles] {
            self.closed.retain(|c| *c != p);
            if on {
                self.open(p);
            } else {
                self.take(p);
            }
        }
        // Onglet affiché de chaque groupe gardé.
        for g in self.groups_mut() {
            if let Some((_, a)) = shown.iter().find(|(id, _)| *id == g.id)
                && g.tabs.contains(a)
            {
                g.active = *a;
            }
        }
    }

    /// Panneau proposé dans cette disposition (Composants et Styles du site : ressources en
    /// panneaux séparés seulement).
    pub fn available(&self, p: PanelId) -> bool {
        !p.individual() || self.individual_assets
    }

    /// Rouvre un panneau fermé (ou l'affiche s'il est ouvert) : dans le premier groupe de son côté.
    pub fn open(&mut self, p: PanelId) {
        if !self.available(p) {
            return;
        }
        self.hidden = false;
        if self.group_of(p).is_some() {
            self.activate(p);
            return;
        }
        // À côté de ses voisins de la disposition par défaut (Pages avec Composants et Médias,
        // Variables après Calques), sinon dans une colonne de son côté.
        if let Some((group, index)) = self.default_spot(p) {
            self.put(p, Drop::Join { group, index });
            return;
        }
        let side = p.home();
        let first = match side {
            Side::Left => self.left.last().map(|g| g.id),
            Side::Right => self.right.first().map(|g| g.id),
        };
        match first {
            Some(group) => {
                self.put(
                    p,
                    Drop::Join {
                        group,
                        index: usize::MAX,
                    },
                );
            }
            None => {
                self.put(p, Drop::Column { side });
            }
        }
    }

    /// Place d'un panneau d'après la disposition par défaut : après le voisin qui le précède
    /// (sinon avant celui qui le suit) dans le groupe où ce voisin se trouve.
    fn default_spot(&self, p: PanelId) -> Option<(u32, usize)> {
        let def = Layout::default();
        let find = |n: PanelId| {
            self.groups()
                .find_map(|g| Some((g.id, g.tabs.iter().position(|t| *t == n)?)))
        };
        // Ressources séparées : Composants avant Ressources, Styles du site après (D-209).
        match p {
            PanelId::Components => {
                if let Some(at) = find(PanelId::Assets) {
                    return Some(at);
                }
            }
            PanelId::SiteStyles => {
                if let Some((g, i)) = find(PanelId::Assets) {
                    return Some((g, i + 1));
                }
            }
            _ => {}
        }
        // Panneau fermé par défaut : après les calques.
        let Some(g) = def.groups().find(|g| g.tabs.contains(&p)) else {
            return find(PanelId::Layers).map(|(g, i)| (g, i + 1));
        };
        let tabs = &g.tabs;
        let at = tabs.iter().position(|t| *t == p)?;
        tabs[..at]
            .iter()
            .rev()
            .find_map(|n| find(*n).map(|(g, i)| (g, i + 1)))
            .or_else(|| tabs[at + 1..].iter().find_map(|n| find(*n)))
    }

    /// Disposition relue (fichier d'une version précédente, modifiée à la main) : chaque panneau
    /// présent une fois, panneaux nouveaux ajoutés, largeurs bornées.
    pub fn normalize(mut self) -> Self {
        let mut seen = Vec::new();
        // Onglet Réglages fondu dans Styles (rubrique « Paramètres avancés ») : retiré des
        // dispositions enregistrées.
        self.closed.retain(|t| *t != PanelId::Settings);
        for g in self.groups_mut() {
            g.tabs.retain(|t| *t != PanelId::Settings);
        }
        // Ressources réunies (D-209) : Composants et Styles du site sont des vues du panneau
        // Ressources, pas des panneaux.
        if !self.individual_assets {
            self.closed.retain(|t| !t.individual());
            for g in self.groups_mut() {
                g.tabs.retain(|t| !t.individual());
            }
        }
        for g in self.groups_mut() {
            g.tabs.retain(|t| {
                if seen.contains(t) {
                    false
                } else {
                    seen.push(*t);
                    true
                }
            });
            if !g.tabs.contains(&g.active)
                && let Some(t) = g.tabs.first()
            {
                g.active = *t;
            }
            if !(g.size.is_finite() && g.size > 0.0) {
                g.size = 1.0;
            }
        }
        self.left.retain(|g| !g.tabs.is_empty());
        self.right.retain(|g| !g.tabs.is_empty());
        self.floats.retain(|f| !f.group.tabs.is_empty());
        self.closed.retain(|c| !seen.contains(c));
        // Panneaux nouveaux ajoutés sans changer l'onglet affiché des groupes.
        let actives: Vec<(u32, PanelId)> = self.groups().map(|g| (g.id, g.active)).collect();
        // Panneau nouveau : ouvert, sauf s'il est fermé dans la disposition par défaut.
        let closed_by_default = Layout::default().closed;
        for p in PanelId::ALL {
            if self.available(p) && !seen.contains(&p) && !self.closed.contains(&p) {
                if closed_by_default.contains(&p) {
                    self.closed.push(p);
                } else {
                    self.open(p);
                }
            }
        }
        for g in self.groups_mut() {
            if let Some((_, a)) = actives.iter().find(|(id, _)| *id == g.id)
                && g.tabs.contains(a)
            {
                g.active = *a;
            }
        }
        // Disposition d'une version précédente : panneaux fermés par défaut depuis (CMS,
        // Variables) fermés une fois ; l'utilisateur peut les rouvrir (menu « Panneaux »).
        if self.revision < 1 {
            for p in [PanelId::Cms, PanelId::Variables] {
                if self.group_of(p).is_some() {
                    self.close(p);
                }
            }
        }
        // Ressources en onglets séparés, par défaut depuis 1.0.1 (D-221) : posées une fois sur
        // une disposition plus ancienne ; le réglage peut les réunir de nouveau.
        if self.revision < 2 {
            self.set_individual(true);
        }
        self.revision = REVISION;
        self.hidden = false;
        self.left_w = self.left_w.clamp(MIN_COL, MAX_COL);
        self.right_w = self.right_w.clamp(MIN_COL, MAX_COL);
        for w in self.widths.values_mut() {
            *w = w.clamp(MIN_COL, MAX_COL);
        }
        self.widths
            .retain(|k, w| w.is_finite() && (k.starts_with("left:") || k.starts_with("right:")));
        self
    }
}

// ------------------------------------------------------------------------------------------------
// Interface

const STORE: &str = "revel.workspace.v1";

fn load() -> Layout {
    window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item(STORE).ok().flatten())
        .and_then(|j| serde_json::from_str::<Layout>(&j).ok())
        .map(Layout::normalize)
        .map(|mut l| {
            l.fill();
            l
        })
        .unwrap_or_default()
}

fn save(l: &Layout) {
    if let (Some(s), Ok(j)) = (
        window().local_storage().ok().flatten(),
        serde_json::to_string(l),
    ) {
        let _ = s.set_item(STORE, &j);
    }
}

/// Ressources séparées, lues hors de l'éditeur (Paramètres de Revel › Éditeur, D-217).
pub fn individual_assets() -> bool {
    load().individual_assets
}

/// Règle les ressources séparées depuis les paramètres de Revel : l'espace de travail ouvert
/// (s'il y en a un) suit tout de suite, sinon la disposition enregistrée est mise à jour.
pub fn set_individual_assets(on: bool) {
    if let Some(dock) = use_context::<Dock>() {
        dock.layout.update(|l| l.set_individual(on));
    } else {
        let mut l = load();
        l.set_individual(on);
        save(&l);
    }
}

/// Rectangle (pixels, relatif à l'espace de travail).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// Onglet en cours de déplacement.
#[derive(Clone, Copy, PartialEq, Debug)]
struct TabDrag {
    panel: PanelId,
    start: (f64, f64),
    pos: (f64, f64),
    active: bool,
}

/// État partagé de l'espace de travail.
#[derive(Clone, Copy)]
pub struct Dock {
    pub layout: RwSignal<Layout>,
    drag: RwSignal<Option<TabDrag>>,
    hint: RwSignal<Option<(Rect, Drop)>>,
    /// Menu de groupe ouvert.
    menu: RwSignal<Option<u32>>,
    root: NodeRef<leptos::html::Div>,
    /// Volets ouverts par-dessus une colonne (réglages d'une page, détails d'un média) : état de
    /// la colonne, qui a sa largeur retenue (D-239).
    overlays: RwSignal<Vec<(Side, &'static str)>>,
    /// Poignée tenue (colonne, séparation, fenêtre) : tailles suivies sans animation.
    resizing: RwSignal<bool>,
}

impl Dock {
    /// Nom affiché d'un panneau : « Ressources » devient « Médias » quand Composants et Styles
    /// ont leur propre panneau (D-217).
    pub fn title(self, ui: Ui, p: PanelId) -> impl Fn() -> String + Send + Sync + Copy + 'static {
        let layout = self.layout;
        let lang = ui.ui_lang;
        move || {
            let key = if p == PanelId::Assets && layout.with(|l| l.individual_assets) {
                "panel-media"
            } else {
                p.key()
            };
            lang.with(|l| crate::tr(l, key, &[]))
        }
    }

    fn origin(self) -> (f64, f64) {
        self.root
            .get_untracked()
            .map(|r| {
                let b = r.get_bounding_client_rect();
                (b.left(), b.top())
            })
            .unwrap_or_default()
    }

    fn rel(self, r: &web_sys::DomRect) -> Rect {
        let (ox, oy) = self.origin();
        Rect {
            x: r.left() - ox,
            y: r.top() - oy,
            w: r.width(),
            h: r.height(),
        }
    }

    /// Dépôt possible sous le pointeur.
    fn target(self, x: f64, y: f64) -> Option<(Rect, Drop)> {
        let el = document().element_from_point(x as f32, y as f32)?;
        self.target_on(el, x, y)
    }

    /// Dépôt possible sous le pointeur, sans tenir compte d'un élément (fenêtre déplacée).
    fn target_except(self, x: f64, y: f64, skip: &web_sys::Element) -> Option<(Rect, Drop)> {
        let list = document().elements_from_point(x as f32, y as f32);
        let el = list
            .iter()
            .filter_map(|v| v.dyn_into::<web_sys::Element>().ok())
            .find(|e| !skip.contains(Some(e)))?;
        self.target_on(el, x, y)
    }

    fn target_on(self, el: web_sys::Element, x: f64, y: f64) -> Option<(Rect, Drop)> {
        if let Some(strip) = el.closest("[data-tabs]").ok().flatten() {
            let group: u32 = strip.get_attribute("data-tabs")?.parse().ok()?;
            let tabs = strip.query_selector_all(".dock-tab").ok()?;
            let mut index = 0;
            for i in 0..tabs.length() {
                if let Some(t) = tabs
                    .item(i)
                    .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
                {
                    let r = t.get_bounding_client_rect();
                    if r.left() + r.width() / 2.0 < x {
                        index = i as usize + 1;
                    }
                }
            }
            return Some((
                self.rel(&strip.get_bounding_client_rect()),
                Drop::Join { group, index },
            ));
        }
        if let Some(body) = el.closest("[data-body]").ok().flatten() {
            let group: u32 = body.get_attribute("data-body")?.parse().ok()?;
            let r = self.rel(&body.get_bounding_client_rect());
            let (_, oy) = self.origin();
            let f = (y - oy - r.y) / r.h.max(1.0);
            return Some(if f < 0.25 {
                (
                    Rect { h: r.h / 2.0, ..r },
                    Drop::Split {
                        group,
                        after: false,
                    },
                )
            } else if f > 0.75 {
                (
                    Rect {
                        y: r.y + r.h / 2.0,
                        h: r.h / 2.0,
                        ..r
                    },
                    Drop::Split { group, after: true },
                )
            } else {
                (
                    r,
                    Drop::Join {
                        group,
                        index: usize::MAX,
                    },
                )
            });
        }
        if let Some(col) = el.closest("[data-col]").ok().flatten() {
            let side = if col.get_attribute("data-col")? == "left" {
                Side::Left
            } else {
                Side::Right
            };
            return Some((
                self.rel(&col.get_bounding_client_rect()),
                Drop::Column { side },
            ));
        }
        if el.closest(".canvas-area").ok().flatten().is_some() {
            let (ox, oy) = self.origin();
            let (fx, fy) = (x - ox - 40.0, y - oy - 14.0);
            return Some((
                Rect {
                    x: fx,
                    y: fy,
                    w: 300.0,
                    h: 420.0,
                },
                Drop::Float { x: fx, y: fy },
            ));
        }
        None
    }
}

pub(crate) fn capture(e: &ev::PointerEvent) {
    if let Some(t) = e
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    {
        let _ = t.set_pointer_capture(e.pointer_id());
    }
}

pub(crate) fn dragging_cursor(cursor: Option<&str>) {
    if let Some(root) = document().document_element() {
        match cursor {
            Some(c) => {
                let _ = root.set_attribute("data-dock-drag", c);
            }
            None => {
                let _ = root.remove_attribute("data-dock-drag");
            }
        }
    }
}

/// Menu contextuel d'un panneau (onglet, bandeau de son groupe) : détacher en fenêtre ou ancrer
/// une fenêtre, fermer.
fn tab_menu(dock: Dock, ui: Ui, panel: PanelId, e: &ev::MouseEvent) {
    use crate::ctxmenu::{CtxItem, open};
    let floating = dock
        .layout
        .with_untracked(|l| l.group_of(panel).is_some_and(|g| l.side_of(g).is_none()));
    let (ox, oy) = dock.origin();
    let (fx, fy) = (
        f64::from(e.client_x()) - ox - 40.0,
        f64::from(e.client_y()) - oy - 14.0,
    );
    let place = if floating {
        CtxItem::new(ui.now("dock-dock", &[]), move || {
            dock.layout.update(|l| {
                l.put(panel, Drop::Column { side: panel.home() });
            })
        })
    } else {
        CtxItem::new(ui.now("dock-float", &[]), move || {
            dock.layout.update(|l| {
                l.put(panel, Drop::Float { x: fx, y: fy });
            })
        })
    };
    let items = vec![
        place.icon(icons::external),
        CtxItem::new(ui.now("dock-close-short", &[]), move || {
            dock.layout.update(|l| l.close(panel))
        })
        .icon(icons::close),
    ];
    open(ui, e, items);
}

/// Onglet d'un panneau : clic = afficher ; glisser = déplacer.
#[component]
fn Tab(dock: Dock, group: u32, panel: PanelId) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let on = move || {
        dock.layout
            .with(|l| l.group(group).is_some_and(|g| g.active == panel))
    };
    let me = NodeRef::<leptos::html::Button>::new();
    Effect::new(move |_| {
        if on()
            && let Some(b) = me.get()
        {
            let opts = web_sys::ScrollIntoViewOptions::new();
            opts.set_block(web_sys::ScrollLogicalPosition::Nearest);
            opts.set_inline(web_sys::ScrollLogicalPosition::Nearest);
            b.scroll_into_view_with_scroll_into_view_options(&opts);
        }
    });
    view! {
        <button class="dock-tab" node_ref=me class:is-on=on role="tab" aria-selected=move || on().to_string()
            data-panel=panel.name() title=dock.title(ui, panel)
            on:pointerdown=move |e: ev::PointerEvent| {
                if e.button() != 0 { return; }
                // Seul onglet d'une fenêtre : le glisser déplace la fenêtre (voir `FloatView`).
                if dock.layout.with_untracked(|l| l.floats.iter().any(|f| f.group.id == group && f.group.tabs.len() == 1)) {
                    return;
                }
                capture(&e);
                let p = (f64::from(e.client_x()), f64::from(e.client_y()));
                dock.drag.set(Some(TabDrag { panel, start: p, pos: p, active: false }));
            }
            on:contextmenu=move |e: ev::MouseEvent| tab_menu(dock, ui, panel, &e)
            on:pointermove=move |e: ev::PointerEvent| {
                let Some(mut d) = dock.drag.get_untracked() else { return };
                let p = (f64::from(e.client_x()), f64::from(e.client_y()));
                if !d.active && (p.0 - d.start.0).abs() + (p.1 - d.start.1).abs() < 6.0 { return; }
                if !d.active { dragging_cursor(Some("grabbing")); }
                d.active = true;
                d.pos = p;
                dock.drag.set(Some(d));
                dock.hint.set(dock.target(p.0, p.1));
            }
            on:pointerup=move |_| {
                let d = dock.drag.get_untracked();
                let hint = dock.hint.get_untracked();
                dock.drag.set(None);
                dock.hint.set(None);
                dragging_cursor(None);
                match d {
                    Some(d) if d.active => {
                        if let Some((_, drop)) = hint {
                            dock.layout.update(|l| { l.put(d.panel, drop); });
                        }
                    }
                    Some(_) => dock.layout.update(|l| l.activate(panel)),
                    None => {}
                }
            }>
            <span class="dock-tab-label">{dock.title(ui, panel)}</span>
        </button>
    }
}

/// Groupe d'onglets : barre d'onglets, menu, panneaux (tous montés, l'actif visible : l'état de
/// chaque panneau est gardé d'un onglet à l'autre).
#[component]
fn GroupView(
    dock: Dock,
    id: u32,
    tabs: Vec<PanelId>,
    /// Poignée de redimensionnement au-dessus (groupe qui n'est pas le premier de sa colonne).
    #[prop(optional)]
    side: Option<Side>,
    #[prop(optional)] floating: bool,
    panel: fn(PanelId) -> AnyView,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let active = move || dock.layout.with(|l| l.group(id).map(|g| g.active));
    let first = move || {
        side.is_none_or(|s| {
            dock.layout.with(|l| match s {
                Side::Left => l.left.first().map(|g| g.id) == Some(id),
                Side::Right => l.right.first().map(|g| g.id) == Some(id),
            })
        })
    };
    let size = move || {
        dock.layout
            .with(|l| l.group(id).map(|g| g.size).unwrap_or(1.0))
    };
    // Redimensionnement avec le groupe précédent de la colonne.
    let split = StoredValue::new(None::<(f64, f64, f64, f64, f64)>);
    let me = NodeRef::<leptos::html::Section>::new();
    let tabs2 = tabs.clone();
    let tabs3 = tabs.clone();
    let tabs4 = StoredValue::new(tabs.clone());
    let wheel_acc = StoredValue::new(0.0f64);
    view! {
        <section class="dock-group" class:is-floating=floating node_ref=me
            style:flex-grow=move || size().to_string() data-group=id>
            {move || (!floating && !first()).then(|| view! {
                <div class="dock-split" role="separator" aria-orientation="horizontal"
                    on:pointerdown=move |e: ev::PointerEvent| {
                        capture(&e);
                        let Some(el) = me.get_untracked() else { return };
                        let Some(prev) = el.previous_element_sibling() else { return };
                        let (hp, hc) = (prev.get_bounding_client_rect().height(), el.get_bounding_client_rect().height());
                        let (sp, sc) = dock.layout.with_untracked(|l| {
                            let col = match side { Some(Side::Left) => &l.left, _ => &l.right };
                            let i = col.iter().position(|g| g.id == id).unwrap_or(0);
                            (col.get(i.wrapping_sub(1)).map(|g| g.size).unwrap_or(1.0), col.get(i).map(|g| g.size).unwrap_or(1.0))
                        });
                        split.set_value(Some((f64::from(e.client_y()), hp, hc, sp, sc)));
                        dock.resizing.set(true);
                        dragging_cursor(Some("row-resize"));
                    }
                    on:pointermove=move |e: ev::PointerEvent| {
                        let Some((y0, hp, hc, sp, sc)) = split.get_value() else { return };
                        let dy = f64::from(e.client_y()) - y0;
                        let total = hp + hc;
                        let np = (hp + dy).clamp(72.0, total - 72.0);
                        let weight = sp + sc;
                        dock.layout.update(|l| {
                            let col = match side { Some(Side::Left) => &mut l.left, _ => &mut l.right };
                            if let Some(i) = col.iter().position(|g| g.id == id) && i > 0 {
                                col[i - 1].size = weight * np / total;
                                col[i].size = weight * (total - np) / total;
                            }
                        });
                    }
                    on:pointerup=move |_| { split.set_value(None); dock.resizing.set(false); dragging_cursor(None); }
                    on:pointercancel=move |_| { split.set_value(None); dock.resizing.set(false); dragging_cursor(None); }
                    // Double-clic : hauteurs par défaut, animées (demandes du 12/12 et du 14/12/2026).
                    on:dblclick=move |_| dock.layout.update(|l| l.reset_split(side.unwrap_or(Side::Right), id))
                    title=ui.t("dock-split-help")></div>
            })}
            <header class="dock-head" on:contextmenu=move |e: ev::MouseEvent| {
                if let Some(p) = active() { tab_menu(dock, ui, p, &e) }
            }
                on:wheel=move |e: ev::WheelEvent| {
                    // Molette sur le haut du panneau : onglet suivant ou précédent du groupe, comme
                    // After Effects (audit du 24/11/2026). Pavé tactile : un onglet par geste
                    // d'environ 60 px ; défilement horizontal (Maj) : onglets qui ne tiennent pas.
                    if e.shift_key() || e.delta_x().abs() > e.delta_y().abs() {
                        if let Some(t) = e.current_target()
                            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            .and_then(|h| h.query_selector(".dock-tabs").ok().flatten())
                        {
                            t.set_scroll_left(t.scroll_left() + (e.delta_y() + e.delta_x()) as i32);
                        }
                        return;
                    }
                    e.prevent_default();
                    let acc = wheel_acc.get_value() + e.delta_y();
                    if acc.abs() < 60.0 && e.delta_mode() == 0 {
                        wheel_acc.set_value(acc);
                        return;
                    }
                    wheel_acc.set_value(0.0);
                    let list = tabs4.get_value();
                    let Some(i) = active().and_then(|a| list.iter().position(|p| *p == a)) else { return };
                    let next = if acc > 0.0 { i + 1 } else { i.wrapping_sub(1) };
                    if let Some(p) = list.get(next).copied() {
                        dock.layout.update(|l| l.activate(p));
                    }
                }>
                <div class="dock-tabs" role="tablist" data-tabs=id>
                    {tabs.iter().map(|p| view! { <Tab dock group=id panel=*p/> }).collect_view()}
                </div>
                <div class="dock-menu-wrap">
                    <button class="icon-btn icon-btn--small dock-menu-btn" title=ui.t("dock-menu") aria-label=ui.t("dock-menu")
                        on:click=move |_| dock.menu.update(|m| *m = if *m == Some(id) { None } else { Some(id) })>
                        {icons::more()}
                    </button>
                    <Show when=move || dock.menu.get() == Some(id)>
                        <div class="dock-menu pop" role="menu">
                            {tabs3.iter().map(|p| {
                                let p = *p;
                                view! {
                                    <button class="menu-item menu-item--check" role="menuitemradio"
                                        aria-checked=move || (active() == Some(p)).to_string()
                                        on:click=move |_| { dock.menu.set(None); dock.layout.update(|l| l.activate(p)); }>
                                        <span class="menu-check">{move || (active() == Some(p)).then(icons::check)}</span>
                                        <span>{dock.title(ui, p)}</span>
                                    </button>
                                }
                            }).collect_view()}
                            <hr class="menu-sep"/>
                            {move || active().map(|p| view! {
                                <button class="menu-item" role="menuitem" on:click=move |_| {
                                    dock.menu.set(None);
                                    dock.layout.update(|l| {
                                        let (x, y) = (120.0, 60.0);
                                        l.put(p, Drop::Float { x, y });
                                    });
                                }>{ui.t("dock-float")}</button>
                                <button class="menu-item" role="menuitem" on:click=move |_| {
                                    dock.menu.set(None);
                                    dock.layout.update(|l| l.close(p));
                                }>{move || ui.tx("dock-close", &[("panel", dock.title(ui, p)())])}</button>
                            })}
                        </div>
                    </Show>
                </div>
            </header>
            <div class="dock-body" data-body=id>
                {tabs2.into_iter().map(|p| view! {
                    <div class="dock-panel" data-panel=p.name() class:is-on=move || active() == Some(p)
                        role="tabpanel" aria-label=dock.title(ui, p)>
                        {panel(p)}
                    </div>
                }).collect_view()}
            </div>
        </section>
    }
}

/// Colonne de groupes ; poignée de largeur côté canevas.
#[component]
fn Column(dock: Dock, side: Side, panel: fn(PanelId) -> AnyView) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let groups = move || {
        dock.layout.with(|l| {
            match side {
                Side::Left => &l.left,
                Side::Right => &l.right,
            }
            .iter()
            .map(|g| (g.id, g.tabs.clone()))
            .collect::<Vec<_>>()
        })
    };
    let width = move || {
        let overlay = dock.overlay_on(side);
        dock.layout.with(|l| {
            let (empty, folded) = match side {
                Side::Left => (l.left.is_empty(), l.fold_left),
                Side::Right => (l.right.is_empty(), l.fold_right),
            };
            if l.hidden || empty || folded {
                0.0
            } else {
                l.width_of(side, overlay)
            }
        })
    };
    let resize = StoredValue::new(None::<(f64, f64)>);
    // Colonne masquée puis remontrée (Ctrl+\, languette) : son contenu garde sa largeur pendant
    // qu'elle glisse, au lieu d'être tassé (charte 10.1, panneau qui se ferme ou s'ouvre).
    let shown_w = StoredValue::new(0.0f64);
    let opening = RwSignal::new(false);
    Effect::new(move |prev: Option<f64>| {
        let w = width();
        if w > 0.0 {
            shown_w.set_value(w);
        }
        if prev == Some(0.0) && w > 0.0 {
            opening.set(true);
            set_timeout(
                move || {
                    let _ = opening.try_set(false);
                },
                std::time::Duration::from_millis(240),
            );
        }
        w
    });
    view! {
        <div class=move || format!("dock-col dock-col--{}", if side == Side::Left { "left" } else { "right" })
            class:is-empty=move || width() == 0.0
            class:is-opening=move || opening.get()
            data-col=if side == Side::Left { "left" } else { "right" }
            style:--col-w=move || { width(); format!("{}px", shown_w.get_value()) }
            style:width=move || format!("{}px", width())>
            <For each=groups key=|(id, tabs)| (*id, tabs.clone()) let:g>
                <GroupView dock id=g.0 tabs=g.1 side=side panel/>
            </For>
            <div class="dock-resize" role="separator" aria-orientation="vertical"
                on:pointerdown=move |e: ev::PointerEvent| {
                    capture(&e);
                    resize.set_value(Some((f64::from(e.client_x()), width())));
                    dock.resizing.set(true);
                    dragging_cursor(Some("col-resize"));
                }
                on:pointermove=move |e: ev::PointerEvent| {
                    let Some((x0, w0)) = resize.get_value() else { return };
                    let dx = f64::from(e.client_x()) - x0;
                    let w = (if side == Side::Left { w0 + dx } else { w0 - dx }).clamp(MIN_COL, MAX_COL);
                    let overlay = dock.overlay_on(side);
                    dock.layout.update(|l| l.set_width(side, overlay, w));
                }
                on:pointerup=move |_| { resize.set_value(None); dock.resizing.set(false); dragging_cursor(None); }
                on:pointercancel=move |_| { resize.set_value(None); dock.resizing.set(false); dragging_cursor(None); }
                // Double-clic : largeur par défaut de l'état montré, animée (demandes du 12/12 et
                // du 14/12/2026).
                on:dblclick=move |_| {
                    let overlay = dock.overlay_on(side);
                    dock.layout.update(|l| l.reset_width(side, overlay));
                }
                title=ui.t("dock-resize-help")></div>
        </div>
    }
}

/// Fenêtre flottante : barre d'onglets à glisser pour la déplacer, poignée de taille.
#[component]
fn FloatView(
    dock: Dock,
    id: u32,
    tabs: Vec<PanelId>,
    panel: fn(PanelId) -> AnyView,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let geom = move || {
        dock.layout.with(|l| {
            l.floats
                .iter()
                .find(|f| f.group.id == id)
                .map(|f| (f.x, f.y, f.w, f.h))
                .unwrap_or_default()
        })
    };
    let moving = StoredValue::new(None::<(f64, f64, f64, f64)>);
    let sizing = StoredValue::new(None::<(f64, f64, f64, f64)>);
    let me = NodeRef::<leptos::html::Div>::new();
    let update = move |f: &dyn Fn(&mut Float)| {
        dock.layout.update(|l| {
            if let Some(x) = l.floats.iter_mut().find(|x| x.group.id == id) {
                f(x);
            }
        })
    };
    // Fenêtre déplacée par tout son bandeau (poignée, barre d'onglets ; un onglet seul compris) ;
    // Maj maintenue : emplacement d'ancrage montré sous le pointeur, la fenêtre s'y range au
    // relâchement.
    let start_move = move |e: &ev::PointerEvent| {
        if e.button() != 0 {
            return;
        }
        let Some(t) = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let closest = |sel: &str| t.closest(sel).ok().flatten().is_some();
        let single = dock.layout.with_untracked(|l| {
            l.floats
                .iter()
                .any(|f| f.group.id == id && f.group.tabs.len() == 1)
        });
        if !closest(".dock-float-grip, .dock-head")
            || closest(".dock-menu-wrap")
            || (closest(".dock-tab") && !single)
        {
            return;
        }
        e.prevent_default();
        capture(e);
        let (x, y, _, _) = geom();
        moving.set_value(Some((
            f64::from(e.client_x()),
            f64::from(e.client_y()),
            x,
            y,
        )));
        dragging_cursor(Some("move"));
    };
    let move_to = move |e: &ev::PointerEvent| {
        let Some((x0, y0, fx, fy)) = moving.get_value() else {
            return;
        };
        let (cx, cy) = (f64::from(e.client_x()), f64::from(e.client_y()));
        let (nx, ny) = ((fx + cx - x0).max(0.0), (fy + cy - y0).max(0.0));
        update(&|f| {
            f.x = nx;
            f.y = ny;
        });
        let hint = if e.shift_key() {
            me.get_untracked()
                .and_then(|el| dock.target_except(cx, cy, &el))
                .filter(|(_, d)| !matches!(d, Drop::Float { .. }))
        } else {
            None
        };
        dock.hint.set(hint);
    };
    let end_move = move |e: &ev::PointerEvent| {
        if moving.get_value().is_none() {
            return;
        }
        moving.set_value(None);
        dragging_cursor(None);
        let hint = dock.hint.get_untracked();
        dock.hint.set(None);
        if let (true, Some((_, drop))) = (e.shift_key(), hint) {
            dock.layout.update(|l| {
                let Some(f) = l.floats.iter().find(|f| f.group.id == id).cloned() else {
                    return;
                };
                let mut tabs = f.group.tabs.into_iter();
                let Some(first) = tabs.next() else { return };
                l.put(first, drop);
                if let Some(g) = l.group_of(first) {
                    for t in tabs {
                        l.put(
                            t,
                            Drop::Join {
                                group: g,
                                index: usize::MAX,
                            },
                        );
                    }
                }
                l.activate(f.group.active);
            });
        }
    };
    view! {
        <div class="dock-float" node_ref=me class:is-hidden=move || dock.layout.with(|l| l.hidden)
            style=move || { let (x, y, w, h) = geom(); format!("left:{x}px;top:{y}px;width:{w}px;height:{h}px") }
            on:pointerdown=move |e: ev::PointerEvent| start_move(&e)
            on:pointermove=move |e: ev::PointerEvent| move_to(&e)
            on:pointerup=move |e: ev::PointerEvent| end_move(&e)
            on:pointercancel=move |_| { moving.set_value(None); dock.hint.set(None); dragging_cursor(None); }>
            <div class="dock-float-grip" title=ui.t("dock-move")></div>
            <GroupView dock id tabs floating=true panel/>
            <div class="dock-float-size" title=ui.t("dock-float-size-help")
                on:pointerdown=move |e: ev::PointerEvent| {
                    capture(&e);
                    let (_, _, w, h) = geom();
                    sizing.set_value(Some((f64::from(e.client_x()), f64::from(e.client_y()), w, h)));
                    dock.resizing.set(true);
                    dragging_cursor(Some("nwse-resize"));
                }
                on:pointermove=move |e: ev::PointerEvent| {
                    let Some((x0, y0, w0, h0)) = sizing.get_value() else { return };
                    let (nw, nh) = (w0 + f64::from(e.client_x()) - x0, h0 + f64::from(e.client_y()) - y0);
                    dock.layout.update(|l| l.set_float_size(id, nw, nh));
                }
                on:pointerup=move |_| { sizing.set_value(None); dock.resizing.set(false); dragging_cursor(None); }
                on:pointercancel=move |_| { sizing.set_value(None); dock.resizing.set(false); dragging_cursor(None); }
                // Double-clic : taille par défaut, animée ; celle retenue pour le panneau oubliée.
                on:dblclick=move |e: ev::MouseEvent| { e.stop_propagation(); dock.layout.update(|l| l.reset_float_size(id)) }></div>
        </div>
    }
}

impl Dock {
    /// Volet `kind` ouvert par-dessus la colonne `side` jusqu'à `on_cleanup` du composant appelant :
    /// la colonne prend la largeur retenue pour lui, et la reprend à la fermeture (animée).
    pub fn overlay(self, side: Side, kind: &'static str) {
        self.overlays.update(|o| o.push((side, kind)));
        on_cleanup(move || {
            let _ = self.overlays.try_update(|o| {
                if let Some(i) = o.iter().rposition(|x| *x == (side, kind)) {
                    o.remove(i);
                }
            });
        });
    }

    /// Volet ouvert par-dessus une colonne (le dernier ouvert).
    fn overlay_on(self, side: Side) -> Option<&'static str> {
        self.overlays
            .with(|o| o.iter().rev().find(|(s, _)| *s == side).map(|(_, k)| *k))
    }

    /// Espace de travail de l'éditeur (disposition relue), fourni comme contexte (barre d'outils
    /// et colonnes).
    pub fn provide() -> Self {
        let dock = Dock {
            layout: RwSignal::new(load()),
            drag: RwSignal::new(None),
            hint: RwSignal::new(None),
            menu: RwSignal::new(None),
            root: NodeRef::new(),
            overlays: RwSignal::new(Vec::new()),
            resizing: RwSignal::new(false),
        };
        provide_context(dock);
        Effect::new(move |_| dock.layout.with(save));
        dock
    }
}

/// Espace de travail : colonnes de panneaux autour du canevas (`children`).
#[component]
pub fn Workspace(panel: fn(PanelId) -> AnyView, children: Children) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let dock = expect_context::<Dock>();
    // Menus fermés par un clic ailleurs ; Ctrl+\ masque ou affiche les panneaux.
    let on_down = window_event_listener(ev::pointerdown, move |e: web_sys::PointerEvent| {
        if dock.menu.get_untracked().is_none() {
            return;
        }
        let inside = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest(".dock-menu-wrap").ok().flatten())
            .is_some();
        if !inside {
            dock.menu.set(None);
        }
    });
    let on_key = window_event_listener(ev::keydown, move |e: web_sys::KeyboardEvent| {
        if (e.ctrl_key() || e.meta_key()) && e.key() == "\\" {
            e.prevent_default();
            dock.layout.update(|l| l.hidden = !l.hidden);
        }
        if e.key() == "Escape" && dock.menu.get_untracked().is_some() {
            dock.menu.set(None);
        }
    });
    let on_blur = window_event_listener(ev::blur, move |_| dock.menu.set(None));
    on_cleanup(move || {
        on_down.remove();
        on_key.remove();
        on_blur.remove();
    });
    let floats = move || {
        dock.layout.with(|l| {
            l.floats
                .iter()
                .map(|f| (f.group.id, f.group.tabs.clone()))
                .collect::<Vec<_>>()
        })
    };
    view! {
        <div class="workspace" node_ref=dock.root class:is-dragging=move || dock.drag.with(|d| d.is_some_and(|d| d.active))
            class:is-resizing=move || dock.resizing.get()>
            <Column dock side=Side::Left panel/>
            {children()}
            <Column dock side=Side::Right panel/>
            <FoldTab dock side=Side::Left/>
            <FoldTab dock side=Side::Right/>
            <For each=floats key=|(id, tabs)| (*id, tabs.clone()) let:f>
                <FloatView dock id=f.0 tabs=f.1 panel/>
            </For>
            {move || dock.hint.get().map(|(r, _)| view! {
                <div class="dock-hint" style=format!("left:{}px;top:{}px;width:{}px;height:{}px", r.x, r.y, r.w, r.h)></div>
            })}
            {move || dock.drag.get().filter(|d| d.active).map(|d| {
                let (ox, oy) = dock.origin();
                view! {
                    <div class="dock-ghost" style=format!("left:{}px;top:{}px", d.pos.0 - ox + 10.0, d.pos.1 - oy + 10.0)>
                        <span>{dock.title(ui, d.panel)}</span>
                    </div>
                }
            })}
        </div>
    }
}

/// Languette d'une colonne, sur son bord côté canevas : la replie ou la rouvre. Montrée quand la
/// fenêtre est étroite (colonnes au-dessus du canevas) ou quand la colonne est repliée.
#[component]
fn FoldTab(dock: Dock, side: Side) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let state = move || {
        dock.layout.with(|l| match side {
            Side::Left => (
                l.fold_left,
                l.left.is_empty() || l.hidden,
                l.width_of(side, dock.overlay_on(side)),
            ),
            Side::Right => (
                l.fold_right,
                l.right.is_empty() || l.hidden,
                l.width_of(side, dock.overlay_on(side)),
            ),
        })
    };
    let toggle = move |_| {
        dock.layout.update(|l| match side {
            Side::Left => l.fold_left = !l.fold_left,
            Side::Right => l.fold_right = !l.fold_right,
        })
    };
    let left = side == Side::Left;
    view! {
        <Show when=move || !state().1>
            <button type="button" class="dock-fold" class:dock-fold--left=left class:dock-fold--right=!left
                class:is-folded=move || state().0
                style=move || {
                    let (folded, _, w) = state();
                    let at = if folded { 0.0 } else { w };
                    if left { format!("left:{at}px") } else { format!("right:{at}px") }
                }
                title=move || ui.tx(if state().0 { "dock-unfold" } else { "dock-fold" }, &[])
                aria-label=move || ui.tx(if state().0 { "dock-unfold" } else { "dock-fold" }, &[])
                aria-expanded=move || (!state().0).to_string()
                on:click=toggle>
                // Flèche dans le sens où la colonne va bouger.
                {move || if state().0 == left { icons::chevron_right() } else { icons::chevron_left() }}
            </button>
        </Show>
    }
}

/// Menu « Panneaux » de la barre d'outils : panneaux ouverts ou fermés, masquer tout, disposition
/// par défaut.
#[component]
pub fn PanelsMenu() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let dock = expect_context::<Dock>();
    view! {
        <details class="bp-menu panels-menu">
            <summary class="icon-btn" title=ui.t("dock-panels") aria-label=ui.t("dock-panels")>{icons::layout()}</summary>
            <div class="bp-pop bp-pop--right panels-pop">
                {move || {
                    let item = move |p: PanelId| {
                        let open = move || dock.layout.with(|l| l.group_of(p).is_some());
                        view! {
                            <button class="menu-item menu-item--check" class:is-on=open role="menuitemcheckbox" data-panel-item=p.name()
                                aria-checked=move || open().to_string()
                                title=p.help().map(|h| ui.t(h))
                                on:click=move |_| dock.layout.update(|l| if l.group_of(p).is_some() { l.close(p) } else { l.open(p) })>
                                <span class="menu-check">{move || open().then(icons::check)}</span>
                                <span>{dock.title(ui, p)}</span>
                            </button>
                        }
                    };
                    let shown: Vec<PanelId> = PanelId::ALL.into_iter().filter(|p| dock.layout.with(|l| l.available(*p))).collect();
                    view! {
                        {shown.iter().copied().filter(|p| !p.advanced()).map(item).collect_view()}
                        // Panneaux du code des gabarits et des classes : section « Advanced » (D-211).
                        <hr class="menu-sep"/>
                        <div class="menu-section" title=ui.t("dock-advanced-help")>{ui.t("dock-advanced")}</div>
                        {shown.iter().copied().filter(|p| p.advanced()).map(item).collect_view()}
                    }
                }}
                <hr class="menu-sep"/>
                <button class="menu-item" on:click=move |_| dock.layout.update(|l| l.hidden = !l.hidden)>
                    <span class="menu-check"></span>
                    <span>{move || ui.tx(if dock.layout.with(|l| l.hidden) { "dock-show-all" } else { "dock-hide-all" }, &[])}</span>
                    <kbd>"Ctrl+\\"</kbd>
                </button>
                <button class="menu-item" on:click=move |_| {
                    let individual = dock.layout.with_untracked(|l| l.individual_assets);
                    let mut l = Layout::default();
                    l.set_individual(individual);
                    dock.layout.set(l);
                }>
                    <span class="menu-check"></span>
                    <span>{ui.t("dock-reset")}</span>
                </button>
                <hr class="menu-sep"/>
                // Ressources en trois panneaux (D-209).
                <label class="menu-item menu-item--switch" title=ui.t("dock-individual-assets-help") data-role="individual-assets">
                    <span class="menu-check"></span>
                    <span>{ui.t("dock-individual-assets")}</span>
                    <span class="switch">
                        <input type="checkbox" role="switch"
                            prop:checked=move || dock.layout.with(|l| l.individual_assets)
                            on:change=move |e| {
                                let on = event_target_checked(&e);
                                dock.layout.update(|l| l.set_individual(on));
                            }/>
                        <span class="switch-track"></span>
                    </span>
                </label>
            </div>
        </details>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_once(l: &Layout) -> bool {
        PanelId::ALL.iter().filter(|p| l.available(**p)).all(|p| {
            l.groups().filter(|g| g.tabs.contains(p)).count() + usize::from(l.closed.contains(p))
                == 1
        })
    }

    #[test]
    fn double_clic_tailles_par_defaut() {
        // Demande du 12/12/2026 : double-clic sur une poignée, taille par défaut.
        let mut l = Layout::default();
        l.left_w = 450.0;
        l.right_w = 210.0;
        l.reset_width(Side::Left, None);
        l.reset_width(Side::Right, None);
        assert_eq!((l.left_w, l.right_w), (INDIVIDUAL_W, 284.0));
        // Hauteurs : parts par défaut (0,32 / 0,68), poids total gardé.
        l.left[0].size = 0.9;
        l.left[1].size = 0.1;
        l.reset_split(Side::Left, 2);
        assert!((l.left[0].size - 0.32).abs() < 1e-9 && (l.left[1].size - 0.68).abs() < 1e-9);
        // Colonne d'une autre forme : moitié-moitié entre les deux groupes, le troisième intact.
        l.put(
            PanelId::Insert,
            Drop::Split {
                group: 2,
                after: true,
            },
        );
        let ids: Vec<u32> = l.left.iter().map(|g| g.id).collect();
        assert_eq!(ids.len(), 3);
        l.left[1].size = 0.6;
        l.left[2].size = 0.2;
        let third = l.left[0].size;
        l.reset_split(Side::Left, ids[2]);
        assert!((l.left[1].size - 0.4).abs() < 1e-9 && (l.left[2].size - 0.4).abs() < 1e-9);
        assert_eq!(l.left[0].size, third);
        // Premier groupe : pas de poignée au-dessus, rien.
        let before = l.clone();
        l.reset_split(Side::Left, ids[0]);
        assert_eq!(l, before);
        // Ressources en un seul panneau : largeur de gauche par défaut = celle de droite.
        l.set_individual(false);
        l.left_w = 400.0;
        l.reset_width(Side::Left, None);
        assert_eq!(l.left_w, 284.0);
    }

    #[test]
    fn largeurs_par_etat() {
        // Demande du 14/12/2026 : taille retenue par sorte de panneau et par état (volet ouvert
        // par-dessus la colonne), double-clic : taille par défaut de l'état montré.
        let mut l = Layout::default();
        assert_eq!(l.width_of(Side::Left, None), INDIVIDUAL_W);
        // Réglage sans volet : largeur de la colonne et de son état.
        l.set_width(Side::Left, None, 360.0);
        assert_eq!(l.left_w, 360.0);
        assert_eq!(l.width_of(Side::Left, None), 360.0);
        // Volet sans largeur à lui : celle de la colonne ; réglée : la sienne, colonne intacte.
        assert_eq!(l.width_of(Side::Left, Some("page-settings")), 360.0);
        l.set_width(Side::Left, Some("page-settings"), 460.0);
        assert_eq!(l.width_of(Side::Left, Some("page-settings")), 460.0);
        assert_eq!(l.width_of(Side::Left, None), 360.0);
        assert_eq!(l.left_w, 360.0);
        // Autre panneau montré dans la colonne : état à part, repris de la colonne au départ.
        l.activate(PanelId::Insert);
        let key = l.state_key(Side::Left, None);
        assert_eq!(key, "left:insert+pages");
        assert_eq!(l.width_of(Side::Left, None), 360.0);
        l.set_width(Side::Left, None, 400.0);
        l.activate(PanelId::Layers);
        assert_eq!(l.width_of(Side::Left, None), 360.0);
        l.activate(PanelId::Insert);
        assert_eq!(l.width_of(Side::Left, None), 400.0);
        // Double-clic dans le volet : largeur par défaut pour lui seulement.
        l.reset_width(Side::Left, Some("page-settings"));
        assert_eq!(l.width_of(Side::Left, Some("page-settings")), INDIVIDUAL_W);
        assert_eq!(l.width_of(Side::Left, None), 400.0);
        // Bornes et nombre d'états retenus.
        l.set_width(Side::Right, Some("x"), 9000.0);
        assert_eq!(l.width_of(Side::Right, Some("x")), MAX_COL);
        for i in 0..100 {
            l.set_width(Side::Right, Some(&format!("e{i}")), 300.0);
        }
        assert!(l.widths.len() <= MAX_STATES);
        // Relue d'un fichier : largeurs bornées, clés inconnues retirées.
        let mut bad = Layout::default();
        bad.widths.insert("left:a".into(), 5000.0);
        bad.widths.insert("ailleurs".into(), 300.0);
        let n = bad.normalize();
        assert_eq!(n.widths.get("left:a"), Some(&MAX_COL));
        assert!(!n.widths.contains_key("ailleurs"));
    }

    #[test]
    fn fenetre_flottante_taille_par_panneau() {
        let mut l = Layout::default();
        assert!(l.put(PanelId::Classes, Drop::Float { x: 10.0, y: 10.0 }));
        let id = l.floats[0].group.id;
        assert_eq!((l.floats[0].w, l.floats[0].h), FLOAT_SIZE);
        l.set_float_size(id, 520.0, 610.0);
        assert_eq!(l.float_size(PanelId::Classes), (520.0, 610.0));
        // Rangée puis détachée de nouveau : sa taille revient.
        l.put(PanelId::Classes, Drop::Column { side: Side::Right });
        assert!(l.floats.is_empty());
        assert!(l.put(PanelId::Classes, Drop::Float { x: 0.0, y: 0.0 }));
        assert_eq!((l.floats[0].w, l.floats[0].h), (520.0, 610.0));
        // Double-clic : taille par défaut, oubliée pour ce panneau.
        let id = l.floats[0].group.id;
        l.reset_float_size(id);
        assert_eq!((l.floats[0].w, l.floats[0].h), FLOAT_SIZE);
        assert_eq!(l.float_size(PanelId::Classes), FLOAT_SIZE);
        // Taille minimale.
        l.set_float_size(id, 10.0, 10.0);
        assert_eq!((l.floats[0].w, l.floats[0].h), (220.0, 160.0));
    }

    #[test]
    fn deplacements() {
        // Ressources réunies : Pages et Ressources dans le premier groupe.
        let mut l = Layout::default();
        l.set_individual(false);
        assert!(all_once(&l));
        // Styles rejoint le groupe des calques, en deuxième position.
        assert!(l.put(PanelId::Styles, Drop::Join { group: 2, index: 1 }));
        assert_eq!(l.group(2).unwrap().tabs[1], PanelId::Styles);
        assert_eq!(l.group(2).unwrap().active, PanelId::Styles);
        // Réordonner dans le même groupe.
        l.put(PanelId::Styles, Drop::Join { group: 2, index: 0 });
        assert_eq!(l.group(2).unwrap().tabs[0], PanelId::Styles);
        // Pages, resté seul dans son groupe, sous les calques : le groupe 1 disparaît.
        l.put(PanelId::Assets, Drop::Join { group: 2, index: 9 });
        assert_eq!(l.group(1).unwrap().tabs, vec![PanelId::Pages]);
        l.put(
            PanelId::Pages,
            Drop::Split {
                group: 2,
                after: true,
            },
        );
        assert!(l.group(1).is_none());
        assert_eq!(l.left.len(), 2);
        assert_eq!(l.left[1].tabs, vec![PanelId::Pages]);
        // Déposer un panneau seul sur son propre groupe : rien.
        let id = l.group_of(PanelId::Pages).unwrap();
        assert!(!l.put(
            PanelId::Pages,
            Drop::Split {
                group: id,
                after: false
            }
        ));
        // Fenêtre flottante, puis retour dans une colonne.
        l.put(PanelId::Styles, Drop::Float { x: 10.0, y: 20.0 });
        assert_eq!(l.floats.len(), 1);
        l.put(PanelId::Styles, Drop::Column { side: Side::Left });
        assert!(l.floats.is_empty());
        assert!(all_once(&l));
        // La colonne de droite peut se vider.
        l.put(PanelId::Interactions, Drop::Column { side: Side::Left });
        l.put(PanelId::Classes, Drop::Column { side: Side::Left });
        assert!(l.right.is_empty());
        assert!(all_once(&l));
    }

    /// Ressources réunies ou séparées (D-209) ; séparées par défaut depuis 1.0.1 (D-221).
    #[test]
    fn ressources_separees() {
        let four = vec![
            PanelId::Pages,
            PanelId::Components,
            PanelId::Assets,
            PanelId::SiteStyles,
        ];
        let mut l = Layout::default();
        assert!(l.individual_assets && l.left[0].tabs == four && l.left_w >= INDIVIDUAL_W);
        assert!(l.available(PanelId::Components) && l.available(PanelId::SiteStyles));
        assert_eq!(l.clone().normalize().left[0].tabs, four);
        l.set_individual(false);
        assert_eq!(l.left[0].tabs, vec![PanelId::Pages, PanelId::Assets]);
        assert!(!l.available(PanelId::Components) && !l.available(PanelId::SiteStyles));
        // Choix « réunies » gardé une fois la révision 2 passée.
        let back: Layout = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(
            back.normalize().left[0].tabs,
            vec![PanelId::Pages, PanelId::Assets]
        );
        l.set_individual(true);
        assert_eq!(l.left[0].tabs, four);
        assert_eq!(l.left[0].active, PanelId::Pages);
        assert!(all_once(&l));
        // Fermé puis rouvert : à sa place, autour des ressources.
        l.close(PanelId::SiteStyles);
        l.open(PanelId::SiteStyles);
        assert_eq!(l.left[0].tabs[3], PanelId::SiteStyles);
        // Relu : gardé.
        let back: Layout = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(back.normalize().left[0].tabs.len(), 4);
        // Disposition de 1.0 (révision 1, ressources réunies) : séparées une fois à la relecture.
        let mut old = Layout::default();
        old.set_individual(false);
        old.revision = 1;
        let n = old.normalize();
        assert!(n.individual_assets && n.left[0].tabs == four && n.revision == REVISION);
        assert!(all_once(&n));
    }

    #[test]
    fn fermer_rouvrir_et_relire() {
        let mut l = Layout::default();
        assert!(l.group_of(PanelId::Cms).is_none());
        l.close(PanelId::Insert);
        assert!(l.group_of(PanelId::Insert).is_none());
        assert!(all_once(&l));
        l.open(PanelId::Insert);
        l.open(PanelId::Cms);
        assert!(l.group_of(PanelId::Insert).is_some() && l.group_of(PanelId::Cms).is_some());
        assert!(all_once(&l));
        // Rouvert à sa place : Pages en tête du groupe des composants et médias.
        let mut r = Layout::default();
        r.close(PanelId::Pages);
        r.open(PanelId::Pages);
        assert_eq!(r.left[0].tabs[0], PanelId::Pages);
        assert_eq!(r.left[1].active, PanelId::Layers);
        // Disposition d'une version sans « Variables » : panneau fermé (comme par défaut) ;
        // rouvert, il vient à côté des calques.
        let mut old = Layout::default();
        old.left[1].tabs = vec![PanelId::Layers, PanelId::Cms, PanelId::Insert];
        old.closed.clear();
        let mut n = old.normalize();
        assert!(n.closed.contains(&PanelId::Variables));
        n.open(PanelId::Variables);
        assert_eq!(
            n.left[1].tabs,
            vec![
                PanelId::Layers,
                PanelId::Variables,
                PanelId::Cms,
                PanelId::Insert
            ]
        );
        // Disposition d'une version antérieure à la révision 1 : CMS et Variables fermés une fois.
        let mut v0 = Layout::default();
        v0.left[1].tabs = vec![
            PanelId::Layers,
            PanelId::Variables,
            PanelId::Cms,
            PanelId::Insert,
        ];
        v0.closed.clear();
        v0.revision = 0;
        let n0 = v0.normalize();
        assert!(n0.group_of(PanelId::Cms).is_none() && n0.group_of(PanelId::Variables).is_none());
        assert_eq!(n0.revision, REVISION);
        let mut reopened = n0.clone();
        reopened.open(PanelId::Cms);
        assert!(reopened.normalize().group_of(PanelId::Cms).is_some());
        // Disposition abîmée : doublons retirés, panneaux manquants ajoutés, largeurs bornées.
        let mut bad = Layout::default();
        bad.left[0].tabs.push(PanelId::Layers);
        bad.right[0].tabs.retain(|t| *t != PanelId::Interactions);
        // Ancien onglet Réglages : retiré.
        bad.right[0].tabs.push(PanelId::Settings);
        bad.left_w = 5000.0;
        let n = bad.normalize();
        assert!(all_once(&n));
        assert!(n.group_of(PanelId::Settings).is_none());
        assert_eq!(n.left_w, MAX_COL);
        let json = serde_json::to_string(&n).unwrap();
        assert_eq!(serde_json::from_str::<Layout>(&json).unwrap(), n);
    }
}
