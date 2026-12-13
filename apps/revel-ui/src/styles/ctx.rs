//! Contexte du panneau de styles : cible (classe, état, point de rupture), origine des valeurs,
//! écriture des déclarations et aperçu pendant un geste.

use crate::Ui;
use crate::editor::Ed;
use leptos::prelude::*;
use revel_edit::Command;
use revel_model::{Breakpoint, Decl, StyleItem, StyleRule};
use revel_style::values;

/// Propriétés dont le canevas renvoie la valeur effective pour l'élément sélectionné.
const WATCHED: &[&str] = &[
    "display",
    "flex-direction",
    "flex-wrap",
    "justify-content",
    "align-items",
    "justify-items",
    "gap",
    "row-gap",
    "column-gap",
    "grid-template-columns",
    "grid-template-rows",
    "grid-auto-flow",
    "align-content",
    "grid-column",
    "grid-row",
    "justify-self",
    "align-self",
    "order",
    "flex",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "width",
    "height",
    "min-width",
    "max-width",
    "min-height",
    "max-height",
    "overflow",
    "object-fit",
    "object-position",
    "aspect-ratio",
    "position",
    "top",
    "right",
    "bottom",
    "left",
    "z-index",
    "font-family",
    "font-size",
    "font-weight",
    "line-height",
    "letter-spacing",
    "color",
    "text-align",
    "text-transform",
    "font-style",
    "text-decoration-line",
    "background-color",
    "background-image",
    "background-size",
    "background-position",
    "background-repeat",
    "border-width",
    "border-style",
    "border-color",
    "border-top-width",
    "border-right-width",
    "border-bottom-width",
    "border-left-width",
    "border-top-style",
    "border-right-style",
    "border-bottom-style",
    "border-left-style",
    "border-top-color",
    "border-right-color",
    "border-bottom-color",
    "border-left-color",
    "border-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-right-radius",
    "border-bottom-left-radius",
    "opacity",
    "box-shadow",
    "cursor",
    "mix-blend-mode",
    "filter",
    "backdrop-filter",
    "transform",
    "transform-origin",
    "clip-path",
    "text-shadow",
    "transition",
    "white-space",
    "text-wrap",
    "text-overflow",
];

/// Réglages qui se posent sur des lettres choisies dans le texte (D-233) ; les autres réglages
/// de la section Texte valent pour le bloc entier (grisés pendant la modification).
pub const PART_PROPS: &[&str] = &[
    "font-family",
    "font-size",
    "font-weight",
    "font-style",
    "letter-spacing",
    "color",
    "text-transform",
    "text-decoration-line",
    "text-decoration-color",
    "text-decoration-thickness",
    "text-underline-offset",
    "background-color",
    "vertical-align",
    "text-shadow",
    "-webkit-text-stroke-width",
    "-webkit-text-stroke-color",
];

/// Propriétés suivies par le canevas.
pub fn watched() -> Vec<String> {
    WATCHED.iter().map(|p| p.to_string()).collect()
}

/// Origine d'une valeur.
#[derive(Debug, Clone, PartialEq)]
pub enum Origin {
    /// Réglée sur la classe, l'état et le point de rupture affichés.
    Here,
    /// Héritée d'un écran plus large ou de l'état de base (libellé de la source).
    Inherited(String),
    /// Style de texte suivi par le calque (D-207) : nom du style.
    Style(String),
    /// Autre source (autre classe, parent, navigateur) : valeur effective seulement.
    None,
}

/// Valeur réglée ici mais battue par une règle plus forte (D-218).
#[derive(Debug, Clone, PartialEq)]
pub struct Beaten {
    /// Sélecteur de la règle qui l'emporte (`.hero h1`).
    pub selector: String,
    /// Feuille et écran de cette règle (`site.css · (max-width: 991px)`).
    pub source: String,
    /// Valeur en vigueur (celle de cette règle).
    pub value: String,
    /// Valeur réglée ici.
    pub mine: String,
    /// Identifiant de cette règle dans les styles du site, si elle s'y trouve (on peut y écrire).
    pub rule: Option<String>,
}

/// Valeur d'une propriété pour le panneau.
#[derive(Debug, Clone, PartialEq)]
pub struct PropValue {
    /// Valeur réglée ici (`None` si absente ou portée par un raccourci illisible).
    pub here: Option<String>,
    /// Valeur héritée (écran plus large, état de base).
    pub inherited: Option<String>,
    pub origin: Origin,
    /// Valeur effective dans le canevas.
    pub computed: String,
    /// La valeur réglée ici peut être retirée.
    pub resettable: bool,
}

impl PropValue {
    /// Indication affichée quand rien n'est réglé ici : valeur héritée, sinon effective.
    pub fn hint(&self) -> String {
        self.inherited
            .clone()
            .unwrap_or_else(|| self.computed.clone())
    }
    /// Valeur en vigueur.
    pub fn current(&self) -> String {
        self.here.clone().unwrap_or_else(|| self.hint())
    }
    pub fn is_here(&self) -> bool {
        self.origin == Origin::Here
    }
}

/// Nom d'un point de rupture (« Ordinateur », « Jusqu'à 900 px »).
pub fn bp_name(ui: Ui, b: &Breakpoint) -> String {
    match (b.max_width, b.min_width) {
        (Some(w), _) => ui.tx("editor-bp-max", &[("width", w.to_string())]),
        (_, Some(w)) => ui.tx("editor-bp-min", &[("width", w.to_string())]),
        _ => ui.tx("editor-bp-desktop", &[]),
    }
}

/// Points de rupture dont les styles s'appliquent aussi à `cur`, du plus proche au plus lointain
/// (base en dernier) : écrans plus larges pour un « jusqu'à », plus étroits pour un « à partir de ».
fn wider<'a>(bps: &'a [Breakpoint], cur: &Breakpoint) -> Vec<&'a Breakpoint> {
    let base = bps
        .iter()
        .find(|b| b.max_width.is_none() && b.min_width.is_none());
    let mut v: Vec<&Breakpoint> = match (cur.max_width, cur.min_width) {
        (Some(w), _) => {
            let mut v: Vec<_> = bps
                .iter()
                .filter(|b| b.max_width.is_some_and(|x| x > w))
                .collect();
            v.sort_by_key(|b| b.max_width);
            v
        }
        (None, Some(w)) => {
            let mut v: Vec<_> = bps
                .iter()
                .filter(|b| b.min_width.is_some_and(|x| x < w))
                .collect();
            v.sort_by_key(|b| std::cmp::Reverse(b.min_width));
            v
        }
        _ => return Vec::new(),
    };
    v.extend(base);
    v
}

pub(crate) use revel_edit::style::{find_rule, style_command};

/// Source héritée : déclarations, libellé, sélecteur, place de sa dernière règle dans la feuille.
pub type Source = (Vec<Decl>, String, String, usize);

/// Contexte partagé par les contrôles du panneau.
#[derive(Clone, Copy)]
pub struct Sx {
    pub ui: Ui,
    pub ed: Ed,
    /// Classe (ou combinaison de classes) réglée.
    pub selector: RwSignal<String>,
    /// État (`:hover`…), vide pour l'état de base.
    pub state: RwSignal<String>,
    pub media: Memo<Option<String>>,
    /// Règle modifiée (dernière règle du sélecteur et du point de rupture).
    pub rule: Memo<Option<StyleRule>>,
    /// Sources héritées, de la plus proche à la plus lointaine : déclarations, libellé, sélecteur
    /// et place de la dernière règle dans la feuille.
    pub sources: Memo<Vec<Source>>,
    /// Menu ou panneau flottant ouvert (identifiant).
    pub menu: RwSignal<Option<u32>>,
    /// Balise de l'élément sélectionné.
    pub tag: Memo<String>,
    /// Variante du composant ouvert dans le canevas des composants : (classe de l'élément
    /// racine, suffixe de la variante, identifiant de l'élément racine, nom de la variante).
    pub scope: Memo<Option<(String, String, String, String)>>,
    /// Valeurs montrées pendant un geste (glisser un nombre, choisir une couleur) : les champs
    /// les affichent avant qu'elles ne soient écrites.
    pub live: RwSignal<Vec<(String, String)>>,
    /// Style de texte suivi par l'élément sélectionné : (classe, nom) (D-207).
    pub text_style: Memo<Option<(String, String)>>,
    /// Barre de mise en forme du canevas (D-233) : réglages des lettres choisies, même le mot
    /// pris par le double-clic (le panneau, lui, attend un choix de lettres).
    pub bar: bool,
}

/// Sélecteur complet : classe et état ; dans une variante, préfixé par la racine du composant
/// dans cette variante (`.carte:hover .titre`, `.carte.is-sombre`).
pub(crate) fn scoped(
    scope: &Option<(String, String, String, String)>,
    root_selected: bool,
    sel: &str,
    state: &str,
) -> String {
    use super::with_state;
    match scope {
        None => with_state(sel, state),
        Some((root, suffix, _, _)) if root_selected => {
            // Racine : la variante s'ajoute à sa classe (`.carte.is-sombre`, `.carte:hover`).
            let rest = sel.strip_prefix(root.as_str()).unwrap_or(sel);
            with_state(&format!("{root}{suffix}{rest}"), state)
        }
        Some((root, suffix, _, _)) => format!("{root}{suffix} {}", with_state(sel, state)),
    }
}

impl Sx {
    pub fn new(ui: Ui, ed: Ed) -> Self {
        // Cible partagée avec l'éditeur (poignées de taille du canevas).
        let selector = ed.style_sel;
        let state = ed.style_state;
        let scope = Memo::new(move |_| {
            let id = ed.comp.get()?;
            let v = ed.variant.get();
            if v.is_empty() {
                return None;
            }
            ed.doc.with(|d| {
                let c = d.as_ref()?.component(&id)?;
                let var = c.variant(&v)?;
                let root_id = match c.root()? {
                    revel_model::Node::Element { id: Some(r), .. } => r.clone(),
                    _ => return None,
                };
                Some((
                    format!(".{}", c.root_class()?),
                    var.suffix(),
                    root_id,
                    crate::components::variant_label(ui, Some(var)),
                ))
            })
        });
        let root_selected = move || {
            scope.with(|sc| {
                sc.as_ref().is_some_and(|(_, _, r, _)| {
                    ed.selected.with(|s| s.as_ref().is_some_and(|s| &s.id == r))
                })
            })
        };
        let media = Memo::new(move |_| {
            let id = ed.breakpoint.get();
            ed.doc.with(|d| {
                d.as_ref()?
                    .breakpoints
                    .iter()
                    .find(|b| b.id == id)
                    .and_then(|b| b.media())
            })
        });
        let rule = Memo::new(move |_| {
            let sel = scoped(&scope.get(), root_selected(), &selector.get(), &state.get());
            let m = media.get();
            ed.doc.with(|d| find_rule(d.as_ref()?, &sel, &m))
        });
        let sources = Memo::new(move |_| {
            let sel = selector.get();
            let st = state.get();
            let bp = ed.breakpoint.get();
            ed.doc
                .with(|d| {
                    let d = d.as_ref()?;
                    let items = &d.stylesheet.as_ref()?.items;
                    let cur = d.breakpoints.iter().find(|b| b.id == bp)?;
                    let wide = wider(&d.breakpoints, cur);
                    let sc = scope.get();
                    let rs = root_selected();
                    let full = scoped(&sc, rs, &sel, &st);
                    let mut chain: Vec<(String, &Breakpoint)> =
                        wide.iter().map(|b| (full.clone(), *b)).collect();
                    // Variante : valeurs de la variante principale héritées (même état).
                    if sc.is_some() {
                        let base = super::with_state(&sel, &st);
                        chain.push((base.clone(), cur));
                        chain.extend(wide.iter().map(|b| (base.clone(), *b)));
                    }
                    if !st.is_empty() {
                        chain.push((sel.clone(), cur));
                        chain.extend(wide.iter().map(|b| (sel.clone(), *b)));
                    }
                    Some(
                        chain
                            .into_iter()
                            .filter_map(|(s, b)| {
                                let media = b.media();
                                let mut last = 0;
                                let decls: Vec<Decl> = items
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(n, i)| match i {
                                        StyleItem::Rule(r)
                                            if r.selector == s && r.media == media =>
                                        {
                                            last = n;
                                            Some(r.decls.clone())
                                        }
                                        _ => None,
                                    })
                                    .flatten()
                                    .collect();
                                let label = format!("{s} · {}", bp_name(ui, b));
                                (!decls.is_empty()).then(|| (decls, label, s.clone(), last))
                            })
                            .collect(),
                    )
                })
                .unwrap_or_default()
        });
        let tag = Memo::new(move |_| ed.selected.get().map(|s| s.tag).unwrap_or_default());
        let text_style = Memo::new(move |_| {
            // Lettres choisies (D-233) : style de texte de la partie.
            if let Some(ts) = ed
                .text_sel
                .with(|t| t.as_ref().filter(|t| t.active()).map(|t| t.ts.clone()))
            {
                let class = ts.filter(|c| !c.is_empty())?;
                return ed.doc.with(|d| {
                    d.as_ref()?
                        .settings
                        .text_styles
                        .iter()
                        .find(|t| t.class == class)
                        .map(|t| (t.class.clone(), t.name.clone()))
                });
            }
            let t = ed.selected_target()?;
            ed.doc.with(|d| {
                let d = d.as_ref()?;
                let n = revel_edit::address::node(d, &t).ok()?;
                let cs = revel_edit::textstyles::node_classes(n);
                revel_edit::textstyles::style_of(d, &cs).map(|s| (s.class.clone(), s.name.clone()))
            })
        });
        Self {
            ui,
            ed,
            selector,
            state,
            media,
            rule,
            sources,
            menu: RwSignal::new(None),
            tag,
            scope,
            live: RwSignal::new(Vec::new()),
            text_style,
            bar: false,
        }
    }

    /// L'élément sélectionné est la racine du composant ouvert dans une variante.
    pub(crate) fn root_selected(self) -> bool {
        self.scope.with(|sc| {
            sc.as_ref().is_some_and(|(_, _, r, _)| {
                self.ed
                    .selected
                    .with(|s| s.as_ref().is_some_and(|s| &s.id == r))
            })
        })
    }

    /// Sélecteur complet (classe et état ; dans une variante, préfixé par la racine).
    pub fn full_selector(self) -> String {
        scoped(
            &self.scope.get(),
            self.root_selected(),
            &self.selector.get(),
            &self.state.get(),
        )
    }

    /// Sélecteur complet, lecture non suivie (gestionnaires d'événements).
    fn full_selector_now(self) -> String {
        untrack(|| self.full_selector())
    }

    /// Valeur effective dans le canevas.
    pub fn computed(self, prop: &str) -> String {
        if let Some(v) = self.ed.text_sel.with(|t| {
            t.as_ref()
                .filter(|t| self.sel_ok(t))
                .and_then(|t| t.values.get(prop).cloned())
        }) {
            return v;
        }
        self.ed
            .computed
            .with(|c| c.get(prop).cloned().unwrap_or_default())
    }

    /// Lettres choisies dans le texte en cours de modification (D-233) : les réglages de texte
    /// se lisent et se posent sur elles.
    pub fn sel_mode(self) -> bool {
        self.ed
            .text_sel
            .with(|t| t.as_ref().is_some_and(|t| self.sel_ok(t)))
    }

    /// Lettres réglables pour ce contexte (la barre : dès qu'il y en a ; le panneau : choisies).
    fn sel_ok(self, t: &crate::editor::TextSel) -> bool {
        if self.bar {
            t.styles && t.count > 0
        } else {
            t.active()
        }
    }

    fn sel_mode_now(self) -> bool {
        untrack(|| self.sel_mode())
    }

    /// Valeur d'un réglage des lettres choisies : réglée sur la partie (`here`), effective, ou
    /// « Mélangé ».
    fn sel_get(self, prop: &str) -> Option<PropValue> {
        let live = self
            .live
            .with(|l| l.iter().find(|(p, _)| p == prop).map(|(_, v)| v.clone()));
        self.ed.text_sel.with(|t| {
            let t = t.as_ref().filter(|t| self.sel_ok(t))?;
            if !PART_PROPS.contains(&prop) {
                return None;
            }
            if t.mixed.iter().any(|m| m == prop) && live.is_none() {
                return Some(PropValue {
                    here: None,
                    inherited: Some(self.ui.now("styles-mixed", &[])),
                    origin: Origin::None,
                    computed: String::new(),
                    resettable: false,
                });
            }
            let computed = t.values.get(prop).cloned().unwrap_or_default();
            let here = live.or_else(|| t.here.get(prop).cloned());
            Some(PropValue {
                resettable: here.is_some(),
                origin: if here.is_some() {
                    Origin::Here
                } else {
                    Origin::None
                },
                here,
                inherited: None,
                computed,
            })
        })
    }

    /// Valeur d'une propriété et son origine (réactif).
    pub fn get(self, prop: &str) -> PropValue {
        if let Some(pv) = self.sel_get(prop) {
            return pv;
        }
        let live = self
            .live
            .with(|l| l.iter().find(|(p, _)| p == prop).map(|(_, v)| v.clone()));
        // Style de texte suivi (D-207) : sa valeur et la place de sa règle. Une valeur du calque
        // qu'il emporte dans la cascade (classe partagée écrite avant lui) n'est pas montrée.
        use revel_edit::textstyles as ts;
        let style = ts::PROPS
            .contains(&prop)
            .then(|| self.text_style.get())
            .flatten()
            .and_then(|(class, name)| {
                let media = self.media.get();
                self.ed.doc.with(|d| {
                    ts::effective_at(d.as_ref()?, &class, media.as_deref(), prop)
                        .map(|(v, i)| (v, name, i))
                })
            });
        let beaten = |sel: &str, idx: usize| {
            style
                .as_ref()
                .is_some_and(|(_, _, si)| ((0, 1, 0), *si) > (ts::specificity(sel), idx))
        };
        let here_beaten = style.is_some()
            && self.rule.with(|r| {
                r.as_ref().is_some_and(|r| {
                    let idx =
                        r.id.as_deref()
                            .and_then(|id| {
                                self.ed
                                    .doc
                                    .with(|d| revel_edit::style::rule_index(d.as_ref()?, id).ok())
                            })
                            .unwrap_or(0);
                    beaten(&r.selector, idx)
                })
            });
        let here = self
            .rule
            .with(|r| r.as_ref().and_then(|r| values::read(&r.decls, prop)))
            .filter(|_| !here_beaten);
        // Geste en cours : la valeur montrée est celle du geste.
        let here = match (live, here) {
            (Some(v), Some(mut f)) => {
                f.value = Some(v);
                Some(f)
            }
            (Some(v), None) => Some(values::Found {
                value: Some(v),
                via: None,
                important: false,
            }),
            (None, h) => h,
        };
        let inherited = self
            .sources
            .with(|s| {
                s.iter().find_map(|(decls, label, sel, idx)| {
                    values::read(decls, prop).map(|f| (f.value, label.clone(), sel.clone(), *idx))
                })
            })
            .filter(|(_, _, sel, idx)| !beaten(sel, *idx))
            .map(|(v, l, _, _)| (v, l));
        let computed = self.computed(prop);
        let resettable = here.is_some()
            && self.rule.with(|r| {
                r.as_ref()
                    .is_some_and(|r| values::edits(&r.decls, prop, None).is_some())
            });
        match (here, inherited) {
            (Some(f), inh) => PropValue {
                here: f.value,
                inherited: inh.and_then(|(v, _)| v),
                origin: Origin::Here,
                computed,
                resettable,
            },
            (None, Some((v, label))) => PropValue {
                here: None,
                inherited: v,
                origin: Origin::Inherited(label),
                computed,
                resettable: false,
            },
            (None, None) => {
                // Style de texte suivi : ses valeurs viennent après celles du calque (ses règles
                // propres sont écrites après celles du style).
                match style {
                    Some((v, name, _)) => PropValue {
                        here: None,
                        inherited: Some(v),
                        origin: Origin::Style(name),
                        computed,
                        resettable: false,
                    },
                    None => PropValue {
                        here: None,
                        inherited: None,
                        origin: Origin::None,
                        computed,
                        resettable: false,
                    },
                }
            }
        }
    }

    /// Règle plus forte qui l'emporte sur la valeur réglée ici (D-218) : (sélecteur, source,
    /// valeur en vigueur, valeur réglée ici). Lue dans le canevas (règles qui visent l'élément à
    /// sa largeur) ; rien pour un état ou une partie (`:hover`, `::before`).
    pub fn beaten(self, prop: &str) -> Option<Beaten> {
        // Lettres choisies (D-233) : leurs réglages sont écrits pour elles seules.
        if !self.state.get().is_empty() || self.sel_mode() {
            return None;
        }
        let pv = self.get(prop);
        if pv.origin != Origin::Here {
            return None;
        }
        let mine = pv.here.clone()?;
        let win = self.ed.computed.with(|c| {
            let v: serde_json::Value = serde_json::from_str(c.get("--rv-win")?).ok()?;
            let a = v.get(prop)?.as_array()?;
            let s = |i: usize| {
                a.get(i)
                    .and_then(|x| x.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            Some((s(0), s(1), s(2), s(3)))
        })?;
        let norm = |x: &str| {
            x.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .replace(" > ", ">")
                .replace("\"", "'")
                .to_ascii_lowercase()
        };
        let own = norm(&self.full_selector());
        let (sel, media, value, file) = win;
        if norm(&sel) == own || norm(&value) == norm(&mine) {
            return None;
        }
        // Règle du site modifiable (même sélecteur et même écran) : on peut y écrire la valeur.
        let rule = self.ed.doc.with(|d| {
            let d = d.as_ref()?;
            let m = (!media.trim().is_empty()).then(|| norm(&media));
            d.style_rules()
                .filter(|r| norm(&r.selector).split(',').any(|p| p.trim() == norm(&sel)))
                .filter(|r| r.media.as_deref().map(norm) == m)
                .last()
                .and_then(|r| r.id.clone())
        });
        let source = [file, media]
            .into_iter()
            .filter(|x| !x.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        Some(Beaten {
            selector: sel,
            source,
            value,
            mine,
            rule,
        })
    }

    /// Texte de l'origine d'une valeur (menu du libellé).
    pub fn origin_text(self, origin: &Origin) -> String {
        match origin {
            Origin::Here => {
                let bp = self.ed.breakpoint.get();
                let name = self
                    .ed
                    .doc
                    .with(|d| {
                        d.as_ref()?
                            .breakpoints
                            .iter()
                            .find(|b| b.id == bp)
                            .map(|b| bp_name(self.ui, b))
                    })
                    .unwrap_or_default();
                self.ui.tx(
                    "styles-origin-here",
                    &[("source", format!("{} · {name}", self.full_selector()))],
                )
            }
            Origin::Inherited(label) => self
                .ui
                .tx("styles-origin-inherited", &[("source", label.clone())]),
            Origin::Style(name) => self.ui.tx("styles-origin-style", &[("name", name.clone())]),
            Origin::None => self.ui.tx("styles-origin-none", &[]),
        }
    }

    /// Règle une propriété (`None` ou vide : retirée).
    pub fn set(self, prop: &str, value: Option<String>) {
        self.set_many(vec![(prop.to_string(), value)], false);
    }

    /// Règle plusieurs propriétés en une seule étape d'annulation. `coalesce` : fusionnée avec la
    /// précédente si elle porte sur le même champ (flèches du clavier).
    pub fn set_many(self, list: Vec<(String, Option<String>)>, coalesce: bool) {
        self.live.set(Vec::new());
        // Lettres choisies (D-233) : réglages posés sur elles dans le canevas, écrits à la fin de
        // la modification.
        if self.sel_mode_now() {
            self.format(&list, false);
            return;
        }
        // Pas de valeur négative là où elle n'a pas de sens (D-125).
        let list: Vec<(String, Option<String>)> = list
            .into_iter()
            .map(|(p, v)| {
                let v = v.map(|v| revel_style::values::clamp_non_negative(&p, &v));
                (p, v)
            })
            .collect();
        // Épaisseur de bordure ou de contour réglée sans trait : trait plein, sinon rien ne se
        // dessine (D-169).
        let mut list = list;
        let traits: Vec<String> = list
            .iter()
            .filter_map(|(p, v)| {
                let style = format!("{}-style", p.strip_suffix("-width")?);
                let drawn = v.as_deref().is_some_and(|v| {
                    !v.trim().is_empty()
                        && v.trim()
                            .trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%')
                            .parse::<f64>()
                            != Ok(0.0)
                        && (p.starts_with("border") || p.starts_with("outline"))
                });
                let unset = matches!(self.get(&style).current().trim(), "" | "none");
                (drawn && unset && !list.iter().any(|(q, _)| *q == style)).then_some(style)
            })
            .collect();
        list.extend(traits.into_iter().map(|s| (s, Some("solid".to_string()))));
        // Partie « avant » ou « après » : sans `content`, elle n'existe pas. Un contenu vide est
        // posé avec le premier réglage (D-169).
        let part = {
            let st = self.state.get_untracked();
            st.ends_with("::before") || st.ends_with("::after")
        };
        if part
            && list.iter().any(|(_, v)| v.is_some())
            && !list.iter().any(|(p, _)| p == "content")
            && self.rule.with_untracked(|r| {
                r.as_ref()
                    .is_none_or(|r| !r.decls.iter().any(|d| d.prop == "content"))
            })
        {
            list.push(("content".to_string(), Some("\"\"".to_string())));
        }
        // Même modification reçue deux fois avant que le document ne change (Entrée puis
        // `change` d'un même champ) : une seule commande, sinon la règle serait créée deux fois.
        let key = format!(
            "{}|{:?}|{list:?}|{:?}",
            self.full_selector_now(),
            self.media.get_untracked(),
            self.rule.get_untracked()
        );
        let now = js_sys::Date::now();
        if LAST_SET.with(|l| {
            l.borrow()
                .as_ref()
                .is_some_and(|(k, t)| *k == key && now - t < 600.0)
        }) {
            return;
        }
        LAST_SET.with(|l| *l.borrow_mut() = Some((key, now)));
        // Élément sans classe (ni balise choisie) : classe créée d'après sa nature, comme les
        // poignées du canevas.
        if self.selector.get_untracked().is_empty() {
            if let Some((at, node)) = self.ed.selected_node() {
                self.ed.set_props(self.ui, at, node, list);
            }
            return;
        }
        // Mode simple (D-178) : combinaison de classes partagée avec un autre élément ; la
        // valeur va dans une classe propre à l'élément (créée ici).
        if !self.ui.settings.with_untracked(|s| s.classes)
            && self.scope.get_untracked().is_none()
            && let Some((at, node)) = self.ed.selected_node()
        {
            let classes = self
                .ed
                .doc
                .with_untracked(|d| super::set_classes(d.as_ref(), &node));
            let sel = self.selector.get_untracked();
            // Éléments réglés ensemble (D-217) : la classe commune reste la cible.
            let grouped = self.ed.group.with_untracked(|g| {
                g.as_ref()
                    .is_some_and(|(c, ids)| sel == format!(".{c}") && ids.contains(&at.node))
            });
            let own = !grouped
                && super::candidates(&classes)
                    .last()
                    .is_some_and(|c| *c == sel)
                && self.ed.doc.with_untracked(|d| {
                    d.as_ref()
                        .is_some_and(|d| super::combination_shared(d, &at, &classes))
                });
            if own {
                self.ed.set_props(self.ui, at, node, list);
                return;
            }
        }
        // Variante d'un composant dont la racine partage sa classe avec des éléments hors du
        // composant (audit P4) : la racine reçoit d'abord une classe à elle, la règle la vise.
        if self.scope.get_untracked().is_some()
            && let Some(comp) = self.ed.comp.get_untracked()
            && let Some((name, mut cmds)) = self
                .ed
                .doc
                .with_untracked(|d| revel_edit::classes::component_own_root(d.as_ref()?, &comp))
        {
            let old = self
                .scope
                .get_untracked()
                .map(|(root, _, _, _)| root)
                .unwrap_or_default();
            let sel = self.full_selector_now();
            let sel = match sel.strip_prefix(&old) {
                Some(rest) => format!(".{name}{rest}"),
                None => sel,
            };
            let media = self.media.get_untracked();
            let rule = self.ed.doc.with_untracked(|d| {
                let mut tmp = d.clone()?;
                revel_edit::apply(
                    &mut tmp,
                    &Command::Batch {
                        commands: cmds.clone(),
                    },
                )
                .ok()?;
                find_rule(&tmp, &sel, &media)
            });
            if let Some(c) = style_command(rule, sel, media, list) {
                cmds.push(c);
            }
            self.ed
                .apply(self.ui, Command::Batch { commands: cmds }, false);
            return;
        }
        let cmd = style_command(
            self.rule.get_untracked(),
            self.full_selector_now(),
            self.media.get_untracked(),
            list,
        );
        match cmd {
            Some(cmd) => self.ed.apply(self.ui, cmd, coalesce),
            None => self.clear_preview(),
        }
    }

    /// Aperçu dans le canevas pendant un geste, sans écrire le fichier.
    /// Aperçu d'un glisser sur un libellé : la valeur est aussi montrée dans le champ.
    pub fn preview_live(self, list: &[(String, String)]) {
        self.live.set(
            list.iter()
                .filter(|(_, v)| !v.trim().is_empty())
                .cloned()
                .collect(),
        );
        self.preview(list);
    }

    /// Réglages envoyés au canevas pour les lettres choisies (`focus` : le texte reprend la
    /// main).
    pub fn format(self, list: &[(String, Option<String>)], focus: bool) {
        let props: Vec<(String, String)> = list
            .iter()
            .filter(|(p, _)| PART_PROPS.contains(&p.as_str()))
            .map(|(p, v)| {
                let v = v
                    .as_deref()
                    .map(|v| revel_style::values::clamp_non_negative(p, v))
                    .unwrap_or_default();
                (p.clone(), v)
            })
            .collect();
        if props.is_empty() {
            return;
        }
        self.ed
            .post(serde_json::json!({ "type": "format", "props": props, "focus": focus }));
    }

    pub fn preview(self, list: &[(String, String)]) {
        if self.sel_mode_now() {
            let l: Vec<(String, Option<String>)> = list
                .iter()
                .filter(|(_, v)| !v.trim().is_empty())
                .map(|(p, v)| (p.clone(), Some(v.clone())))
                .collect();
            self.format(&l, false);
            return;
        }
        let sel = self.full_selector_now();
        let body: String = list
            .iter()
            .filter(|(_, v)| !v.trim().is_empty())
            .map(|(p, v)| {
                format!(
                    "{p}: {} !important; ",
                    revel_style::values::clamp_non_negative(p, v)
                )
            })
            .collect();
        self.ed.post(serde_json::json!({
            "type": "preview",
            "css": format!("{sel} {{ {body}}}"),
        }));
    }

    pub fn clear_preview(self) {
        self.live.set(Vec::new());
        if self.sel_mode_now() {
            return;
        }
        self.ed
            .post(serde_json::json!({ "type": "preview", "css": "" }));
    }

    /// Ouvre ou ferme un menu.
    pub fn toggle_menu(self, id: u32) {
        self.menu
            .update(|m| *m = if *m == Some(id) { None } else { Some(id) });
    }
}

thread_local! {
    /// Dernière modification envoyée (clé, heure) : doublons rapprochés ignorés.
    static LAST_SET: std::cell::RefCell<Option<(String, f64)>> = const { std::cell::RefCell::new(None) };
}

/// Identifiant unique d'un menu.
pub fn menu_id() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
