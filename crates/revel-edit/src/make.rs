//! Commandes composées (dupliquer, envelopper) et nouveaux nœuds pour l'éditeur.

use revel_model::ids::{child_lists_mut, fresh, node_id_mut};
use revel_model::{Attr, ImageNode, Node, Site};
use std::collections::HashSet;

use crate::EditError;
use crate::address::{self, Branch, Owner, Parent, Target};
use crate::command::Command;

/// Donne de nouveaux identifiants à tous les nœuds structurels d'un sous-arbre.
pub fn refresh_ids(n: &mut Node, taken: &mut HashSet<String>) {
    if let Some(slot) = node_id_mut(n) {
        let id = fresh(taken);
        taken.insert(id.clone());
        *slot = Some(id);
    }
    for list in child_lists_mut(n) {
        for c in list.iter_mut() {
            refresh_ids(c, taken);
        }
    }
}

/// Copie d'un nœud insérée juste après lui. Renvoie la commande et l'identifiant de la copie.
pub fn duplicate(site: &Site, at: &Target) -> Result<(Command, String), EditError> {
    let (parent, index) = address::locate(site, at)?;
    let mut copy = address::node(site, at)?.clone();
    let mut taken = site.node_ids();
    refresh_ids(&mut copy, &mut taken);
    let id = revel_model::ids::node_id(&copy)
        .unwrap_or_default()
        .to_string();
    Ok((
        Command::Insert {
            parent,
            index: index + 1,
            node: copy,
        },
        id,
    ))
}

/// Premier lien d'un sous-arbre (lui-même compris), modifiable.
fn first_link_mut(n: &mut Node) -> Option<&mut Node> {
    if matches!(n, Node::Element { tag, .. } if tag == "a") {
        return Some(n);
    }
    child_lists_mut(n)
        .into_iter()
        .flat_map(|l| l.iter_mut())
        .find_map(first_link_mut)
}

/// Écrit `text` à la place du premier texte non vide de l'élément (sinon l'ajoute).
fn set_first_text(n: &mut Node, text: &str) -> bool {
    let Node::Element { children, .. } = n else {
        return false;
    };
    for c in children.iter_mut() {
        match c {
            Node::Text { text: t } if !t.trim().is_empty() => {
                *t = text.to_string();
                return true;
            }
            Node::Out { .. } => {
                *c = Node::Text {
                    text: text.to_string(),
                };
                return true;
            }
            // Garde de `match` impossible ici : elle emprunterait `c` en écriture.
            #[allow(clippy::collapsible_match)]
            Node::Element { .. } => {
                if set_first_text(c, text) {
                    return true;
                }
            }
            _ => {}
        }
    }
    if children.iter().all(|c| matches!(c, Node::Text { .. })) {
        children.clear();
        children.push(Node::Text {
            text: text.to_string(),
        });
        return true;
    }
    false
}

/// Lien ajouté à la fin d'une liste de liens (barre de navigation, audit M6) : copie du dernier
/// élément, avec le texte `text` et la destination `href` ; liste vide : un lien simple. Renvoie
/// la commande et l'identifiant de l'élément ajouté.
pub fn add_link_item(
    site: &Site,
    list: &Target,
    text: &str,
    href: &str,
) -> Result<(Command, String), EditError> {
    let host = address::node(site, list)?;
    let kids = revel_model::ids::child_lists(host)
        .into_iter()
        .next()
        .ok_or(EditError::NoBranch)?;
    let mut taken = site.node_ids();
    let last = kids
        .iter()
        .rposition(|k| revel_model::ids::node_id(k).is_some());
    let mut item = match last.map(|i| kids[i].clone()) {
        Some(mut copy) => {
            refresh_ids(&mut copy, &mut taken);
            copy
        }
        None => Node::Element {
            id: Some(fresh(&taken)),
            tag: "a".into(),
            attrs: Vec::new(),
            children: vec![Node::Text {
                text: String::new(),
            }],
        },
    };
    if let Some(Node::Element { attrs, .. }) = first_link_mut(&mut item) {
        attrs.retain(|a| !matches!(a.name.as_str(), "href" | "target" | "rel" | "aria-current"));
        attrs.push(revel_model::Attr {
            name: "href".into(),
            value: Some(href.to_string()),
            when: None,
        });
    }
    if let Some(link) = first_link_mut(&mut item) {
        set_first_text(link, text);
    }
    let id = revel_model::ids::node_id(&item)
        .unwrap_or_default()
        .to_string();
    Ok((
        Command::Insert {
            parent: Parent::of(list, Branch::Children),
            index: last.map_or(kids.len(), |i| i + 1),
            node: item,
        },
        id,
    ))
}

/// Élément d'une liste de liens renommé (audit M6) : son premier texte écrit devient `text`.
pub fn rename_link_item(site: &Site, at: &Target, text: &str) -> Result<Command, EditError> {
    let (parent, index) = address::locate(site, at)?;
    let mut node = address::node(site, at)?.clone();
    let done = match first_link_mut(&mut node) {
        Some(link) => set_first_text(link, text),
        None => set_first_text(&mut node, text),
    };
    if !done {
        return Err(EditError::NotFound("texte du lien".into()));
    }
    Ok(Command::Replace {
        parent,
        index,
        node,
    })
}

/// Première image écrite d'un élément (lui-même ou un descendant) : vignette et remplacement
/// des éléments d'un défilement ou d'un carrousel (D-123).
pub fn first_image(n: &Node) -> Option<&revel_model::ImageNode> {
    if let Node::Image(img) = n {
        return Some(img);
    }
    revel_model::ids::child_lists(n)
        .into_iter()
        .flat_map(|l| l.iter())
        .find_map(first_image)
}

fn first_image_mut(n: &mut Node) -> Option<&mut revel_model::ImageNode> {
    if let Node::Image(img) = n {
        return Some(img);
    }
    for l in revel_model::ids::child_lists_mut(n) {
        for c in l.iter_mut() {
            if let Some(i) = first_image_mut(c) {
                return Some(i);
            }
        }
    }
    None
}

/// Ajoute un élément à une suite d'éléments semblables (défilement, carrousel) avec l'image
/// `src` : copie du dernier élément (nouveaux identifiants), sa première image remplacée ; sans
/// élément ou sans image à copier, une image seule. Renvoie la commande et l'identifiant ajouté.
pub fn add_image_item(
    site: &Site,
    list: &Target,
    src: &str,
    alt: &str,
) -> Result<(Command, String), EditError> {
    let host = address::node(site, list)?;
    let kids = revel_model::ids::child_lists(host)
        .into_iter()
        .next()
        .ok_or(EditError::NoBranch)?;
    let mut taken = site.node_ids();
    let template = kids
        .iter()
        .rev()
        .find(|n| matches!(n, Node::Element { .. } | Node::Image(_)) && first_image(n).is_some())
        .cloned();
    let node = match template {
        Some(mut copy) => {
            refresh_ids(&mut copy, &mut taken);
            if let Some(img) = first_image_mut(&mut copy) {
                img.src = crate::canvas::quote(src);
                img.alt = Some(crate::canvas::quote(alt));
            }
            copy
        }
        None => Node::Image(revel_model::ImageNode {
            id: Some(fresh(&taken)),
            src: crate::canvas::quote(src),
            alt: Some(crate::canvas::quote(alt)),
            ..Default::default()
        }),
    };
    let id = revel_model::ids::node_id(&node)
        .unwrap_or_default()
        .to_string();
    Ok((
        Command::Insert {
            parent: Parent::of(list, Branch::Children),
            index: kids.len(),
            node,
        },
        id,
    ))
}

/// Séparateur d'un défilement (D-217).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Separator {
    None,
    Text(String),
    Icon(String),
}

/// Séparateur actuel d'un défilement.
pub fn separator_of(n: &Node) -> Separator {
    let Some(sep) = revel_model::ids::child_lists(n)
        .into_iter()
        .next()
        .and_then(|k| k.iter().find(|c| revel_model::is_separator(c)))
    else {
        return Separator::None;
    };
    if let Node::Element { tag, attrs, .. } = sep
        && tag == "svg"
    {
        let name = attrs
            .iter()
            .find(|a| a.name == "data-icon")
            .and_then(|a| a.value.clone())
            .unwrap_or_default();
        return Separator::Icon(name);
    }
    Separator::Text(text_of(sep))
}

/// Texte écrit d'un élément (ses textes mis bout à bout).
pub fn text_of(n: &Node) -> String {
    match n {
        Node::Text { text } => text.clone(),
        _ => revel_model::ids::child_lists(n)
            .into_iter()
            .flat_map(|l| l.iter())
            .map(text_of)
            .collect(),
    }
}

/// Élément d'un défilement ajouté à la fin (D-217) : texte (copie du dernier élément texte, sinon
/// `span`) ou icône (copie de la dernière icône, sinon icône neuve). Le séparateur n'est jamais
/// pris pour modèle.
pub fn add_ticker_item(
    site: &Site,
    list: &Target,
    text: Option<&str>,
    icon: Option<&str>,
) -> Result<(Command, String), EditError> {
    let host = address::node(site, list)?;
    let kids = revel_model::ids::child_lists(host)
        .into_iter()
        .next()
        .ok_or(EditError::NoBranch)?;
    let mut taken = site.node_ids();
    let is_icon = |n: &Node| matches!(n, Node::Element { tag, .. } if tag == "svg");
    let template = kids
        .iter()
        .rev()
        .filter(|n| !revel_model::is_separator(n))
        .find(|n| match (text, icon) {
            (Some(_), _) => {
                matches!(n, Node::Element { .. }) && !is_icon(n) && first_image(n).is_none()
            }
            _ => is_icon(n),
        })
        .cloned();
    let node = match (template, text, icon) {
        (Some(mut copy), Some(t), _) => {
            refresh_ids(&mut copy, &mut taken);
            set_first_text(&mut copy, t);
            copy
        }
        (None, Some(t), _) => Node::Element {
            id: Some(fresh(&taken)),
            tag: "span".into(),
            attrs: Vec::new(),
            children: vec![Node::Text {
                text: t.to_string(),
            }],
        },
        (Some(Node::Element { attrs, .. }), None, Some(name)) => {
            let mut n = icon_node(Some(fresh(&taken)), name);
            if let Node::Element { attrs: a, .. } = &mut n {
                // Classe et taille de la dernière icône gardées.
                for keep in attrs.iter().filter(|x| {
                    matches!(
                        x.name.as_str(),
                        "class" | "width" | "height" | "stroke-width"
                    )
                }) {
                    if let Some(slot) = a.iter_mut().find(|x| x.name == keep.name) {
                        *slot = keep.clone();
                    }
                }
            }
            n
        }
        (_, None, Some(name)) => icon_node(Some(fresh(&taken)), name),
        _ => return Err(EditError::NotFound("élément".into())),
    };
    let id = revel_model::ids::node_id(&node)
        .unwrap_or_default()
        .to_string();
    // Avant le séparateur s'il est le dernier : il reste rangé à la fin.
    let index = match kids.iter().rposition(revel_model::is_separator) {
        Some(p) if p + 1 == kids.len() => p,
        _ => kids.len(),
    };
    Ok((
        Command::Insert {
            parent: Parent::of(list, Branch::Children),
            index,
            node,
        },
        id,
    ))
}

/// Séparateur d'un défilement remplacé (D-217) : retiré, texte ou icône. Un texte garde la classe
/// et le style du séparateur précédent ; l'élément est caché aux lecteurs d'écran.
pub fn set_separator(
    site: &Site,
    list: &Target,
    sep: &Separator,
) -> Result<Vec<Command>, EditError> {
    let host = address::node(site, list)?;
    let kids = revel_model::ids::child_lists(host)
        .into_iter()
        .next()
        .ok_or(EditError::NoBranch)?;
    let old = kids.iter().position(revel_model::is_separator);
    let mut out = Vec::new();
    let keep: Vec<Attr> = old
        .and_then(|p| match &kids[p] {
            Node::Element { attrs, .. } => Some(
                attrs
                    .iter()
                    .filter(|a| matches!(a.name.as_str(), "class" | "style"))
                    .cloned()
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();
    if let Some(p) = old {
        let id = revel_model::ids::node_id(&kids[p]).ok_or(EditError::NoBranch)?;
        out.push(Command::Remove {
            at: Target {
                owner: list.owner.clone(),
                node: id.to_string(),
            },
        });
    }
    let taken = site.node_ids();
    let part = |attrs: &mut Vec<Attr>| {
        attrs.push(Attr {
            name: revel_model::PART_ATTR.into(),
            value: Some(revel_model::SEPARATOR_PART.into()),
            when: None,
        });
        if !attrs.iter().any(|a| a.name == "aria-hidden") {
            attrs.push(Attr {
                name: "aria-hidden".into(),
                value: Some("true".into()),
                when: None,
            });
        }
    };
    let node = match sep {
        Separator::None => None,
        Separator::Text(t) => {
            let mut attrs = keep;
            part(&mut attrs);
            Some(Node::Element {
                id: Some(fresh(&taken)),
                tag: "span".into(),
                attrs,
                children: vec![Node::Text { text: t.clone() }],
            })
        }
        Separator::Icon(name) => {
            let mut n = icon_node(Some(fresh(&taken)), name);
            if let Node::Element { attrs, .. } = &mut n {
                part(attrs);
            }
            Some(n)
        }
    };
    if let Some(node) = node {
        let len = kids.len() - usize::from(old.is_some());
        out.push(Command::Insert {
            parent: Parent::of(list, Branch::Children),
            index: len,
            node,
        });
    }
    Ok(out)
}

/// Classe commune des éléments d'un défilement (D-217, « Edit items ») : celle que tous portent
/// déjà (hors styles de texte), sinon une classe libre `ticker-item`, `ticker-item-2`… ajoutée à
/// chacun. Renvoie la commande (aucune si la classe est déjà là), la classe et les éléments.
pub fn ticker_items_class(
    site: &Site,
    list: &Target,
) -> Result<(Option<Command>, String, Vec<String>), EditError> {
    let host = address::node(site, list)?;
    let kids = revel_model::ids::child_lists(host)
        .into_iter()
        .next()
        .ok_or(EditError::NoBranch)?;
    let items: Vec<&Node> = kids
        .iter()
        .filter(|k| !revel_model::is_separator(k))
        .filter(|k| matches!(k, Node::Element { .. } | Node::Image(_)))
        .collect();
    let ids: Vec<String> = items
        .iter()
        .filter_map(|k| revel_model::ids::node_id(k).map(str::to_string))
        .collect();
    let classes = |n: &Node| -> Vec<String> {
        let v = match n {
            Node::Element { attrs, .. } => attrs
                .iter()
                .find(|a| a.name == "class")
                .and_then(|a| a.value.clone()),
            Node::Image(img) => img.class.as_deref().and_then(crate::canvas::literal),
            _ => None,
        };
        crate::textstyles::without_styles(
            site,
            &v.unwrap_or_default()
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>(),
        )
    };
    if let Some(first) = items.first() {
        let common = classes(first)
            .into_iter()
            .find(|c| items.iter().all(|n| classes(n).contains(c)));
        if let Some(c) = common.filter(|_| items.len() > 1) {
            return Ok((None, c, ids));
        }
    }
    let taken = |c: &str| {
        site.style_rules().any(|r| {
            crate::merge::selector_classes(&r.selector)
                .iter()
                .any(|x| x == c)
        }) || crate::classes::inventory(site)
            .iter()
            .any(|i| i.name == c && !i.uses.is_empty())
    };
    let name = std::iter::once("ticker-item".to_string())
        .chain((2..).map(|n| format!("ticker-item-{n}")))
        .find(|c| !taken(c))
        .unwrap_or_else(|| "ticker-item".into());
    let mut commands = Vec::new();
    for n in &items {
        let Some(id) = revel_model::ids::node_id(n) else {
            continue;
        };
        let at = Target {
            owner: list.owner.clone(),
            node: id.to_string(),
        };
        match n {
            Node::Element { attrs, .. } => {
                let cur = attrs
                    .iter()
                    .find(|a| a.name == "class")
                    .and_then(|a| a.value.clone())
                    .unwrap_or_default();
                commands.push(Command::SetAttr {
                    at,
                    name: "class".into(),
                    value: Some(format!("{cur} {name}").trim().to_string()),
                });
            }
            Node::Image(img) => {
                let cur = img
                    .class
                    .as_deref()
                    .and_then(crate::canvas::literal)
                    .unwrap_or_default();
                let mut i = img.clone();
                i.class = Some(crate::canvas::quote(format!("{cur} {name}").trim()));
                commands.push(Command::SetImage { at, image: i });
            }
            _ => {}
        }
    }
    Ok((Some(Command::Batch { commands }), name, ids))
}

/// Enveloppe un nœud dans un nouvel élément (`div` par défaut). Renvoie la commande et
/// l'identifiant de l'enveloppe.
pub fn wrap(site: &Site, at: &Target, tag: &str) -> Result<(Command, String), EditError> {
    let (parent, index) = address::locate(site, at)?;
    let taken = site.node_ids();
    let id = fresh(&taken);
    let wrapper = Node::Element {
        id: Some(id.clone()),
        tag: tag.to_string(),
        attrs: Vec::new(),
        children: Vec::new(),
    };
    let wrapper_target = Target {
        owner: at.owner.clone(),
        node: id.clone(),
    };
    Ok((
        Command::Batch {
            commands: vec![
                Command::Insert {
                    parent,
                    index,
                    node: wrapper,
                },
                Command::Move {
                    at: at.clone(),
                    to: Parent::of(&wrapper_target, Branch::Children),
                    index: 0,
                },
            ],
        },
        id,
    ))
}

type Rules = Vec<(&'static str, Vec<(&'static str, &'static str)>)>;

/// Éléments proposés par le panneau « Ajouter ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    Section,
    Container,
    Heading,
    Paragraph,
    Link,
    Button,
    Image,
    List,
    /// Grille de deux colonnes (cellules).
    Grid,
    /// Colonnes côte à côte, qui passent l'une sous l'autre quand la place manque.
    Columns,
    /// Texte riche : titre, paragraphe, liste.
    RichText,
    /// Vidéo (fichier du site).
    Video,
    /// Icône (dessin au trait, couleur du texte).
    Icon,
    /// Code HTML écrit tel quel.
    Embed,
    /// Animation Lottie (6.2) : fichier `.json` des médias, lu par le lecteur du site.
    Lottie,
    /// Onglets (6.3) : un bouton par panneau, le script du site affiche le panneau choisi.
    Tabs,
    /// Accordéon (6.3) : titre qui ouvre son contenu (`details`, sans script).
    Accordion,
    /// Liste de collection : un élément par contenu.
    CollectionList,
    /// En-tête et pied du site (D-182) : une zone commune à toutes les pages, posée dans le gabarit.
    SiteHeader,
    SiteFooter,
    /// Champ CMS (D-182) : texte, image ou lien lu dans un champ du contenu de l'endroit.
    CmsField,
    /// Précédent / suivant (D-218, « Previous / Next » de Framer) : lien vers le contenu qui
    /// précède ou suit celui de la page dans l'ordre de la collection, avec son titre.
    PrevNext,
    /// Sélecteur de langue : un lien par langue du site vers la même page (3.8).
    LocaleSwitch,
    /// Blocs prêts à l'emploi (sections complètes, [`crate::ready`]).
    BlockHero,
    BlockFeatures,
    BlockTextImage,
    BlockCta,
    BlockTestimonial,
    BlockFaq,
    BlockContact,
    /// Formulaire de contact reçu par l'hébergement (5.8).
    BlockForm,
    /// Défilement continu (comme le Ticker de Framer) : ses éléments défilent sans fin
    /// (animation en boucle « ticker » : vitesse, sens, arrêt au survol, bords estompés).
    Ticker,
    /// Carrousel : diapositives côte à côte qui défilent (flèches, compteur), comme le Carousel
    /// de Framer.
    Carousel,
    /// Diaporama : une diapositive à la fois, lecture automatique, points (Slideshow de Framer,
    /// Slider de Webflow).
    Slideshow,
    /// Barre de navigation : marque, liens, bouton « Menu » qui ouvre les liens sur tablette et
    /// téléphone (Navbar de Webflow).
    Navbar,
    /// Lecteur vidéo : image de couverture et bouton de lecture ; l'appui lance la vidéo
    /// (YouTube, Vimeo ou fichier) à leur place, comme le composant YouTube de Framer.
    VideoPlayer,
    /// Filtres de liste : boutons qui n'affichent que les éléments d'une liste dont les
    /// étiquettes contiennent leur valeur.
    ListFilters,
    /// Bandeau de consentement aux cookies (mesure d'audience chargée après accord).
    Consent,
    /// Interrupteur de la musique ou des sons du site (« On / Off »).
    Switch,
    /// Interrupteur clair / sombre (D-149) : bascule le site entre ses couleurs claires et
    /// sombres (Paramètres › Couleurs), choix gardé par le navigateur.
    ThemeSwitch,
    /// Média au survol : vidéo qui montre le média de l'élément survolé (contenus d'une liste
    /// de collection ou éléments choisis), voir [`crate::hover`].
    HoverMedia,
    /// Barre de progression (D-110) : remplie selon le défilement de la colonne qui la contient
    /// (ou de la page), comme le composant ScrollProgress de Framer.
    ScrollProgress,
    /// Image révélée au survol (D-125) : une seconde image par-dessus la première, montrée en
    /// entier, jusqu'au pointeur (volet) ou autour de lui (halo), comme un croquis qui laisse
    /// voir l'œuvre finie.
    Reveal,
    /// Panier et bon de commande (D-129), bloc prêt à l'emploi.
    BlockCart,
    /// Bouton « Ajouter au panier » (D-129) : produit et prix ajoutés au panier du site.
    CartAdd,
    /// Pastille de panier (D-209) : lien vers la page du panier, icône et nombre d'articles
    /// (`data-revel-cart-count`, masqué tant que le panier est vide).
    CartBadge,
    /// Horloge (D-158) : heure ou date du visiteur, dans la langue de la page, comme le
    /// composant « Time & Date » de Framer.
    Clock,
    /// Toile de pixels (D-158) : dessin ou traînée de pixels sous le pointeur, comme le
    /// composant « Pixel Trail » de Framer.
    Pixels,
    /// Modèle 3D (D-160) : fichier GLB ou glTF des médias, affiché par three.js, avec ses
    /// boutons (recadrer, plein écran).
    Model,
    /// Scène Marmoset (D-160) : fichier `.mview` de Marmoset Toolbag, lecteur de Marmoset.
    Mview,
    /// Sommaire (D-172) : un lien par titre de la page (ou d'une zone), sur le modèle de son
    /// premier lien ; lien de la partie lue marqué `is-active`.
    Toc,
    /// Défilement de côté (D-217) : épinglé, ses éléments avancent de côté avec le défilement de
    /// la page (`data-revel-hscroll`).
    HScroll,
    /// Zone de glisser (D-217) : ses éléments se lancent et se poussent, réglés tous ensemble
    /// (`data-revel-dragzone`).
    DragZone,
    /// Recherche (D-237) : dans la page, dans le site ou dans une liste du CMS, boutons de filtres
    /// associés, quatre allures (voir [`crate::search`]).
    Search,
}

impl Preset {
    /// Bloc prêt à l'emploi correspondant.
    pub fn block(self) -> Option<crate::ready::Block> {
        use crate::ready::Block;
        Some(match self {
            Preset::BlockHero => Block::Hero,
            Preset::BlockFeatures => Block::Features,
            Preset::BlockTextImage => Block::TextImage,
            Preset::BlockCta => Block::CallToAction,
            Preset::BlockTestimonial => Block::Testimonial,
            Preset::BlockFaq => Block::Faq,
            Preset::BlockContact => Block::Contact,
            Preset::BlockForm => Block::Form,
            Preset::BlockCart => Block::Cart,
            _ => return None,
        })
    }

    pub const ALL: [Preset; 54] = [
        Preset::Section,
        Preset::Container,
        Preset::Heading,
        Preset::Paragraph,
        Preset::Link,
        Preset::Button,
        Preset::Image,
        Preset::List,
        Preset::Grid,
        Preset::Columns,
        Preset::RichText,
        Preset::Video,
        Preset::Icon,
        Preset::Embed,
        Preset::Lottie,
        Preset::Tabs,
        Preset::Accordion,
        Preset::CollectionList,
        Preset::CmsField,
        Preset::PrevNext,
        Preset::SiteHeader,
        Preset::SiteFooter,
        Preset::LocaleSwitch,
        Preset::BlockHero,
        Preset::BlockFeatures,
        Preset::BlockTextImage,
        Preset::BlockCta,
        Preset::BlockTestimonial,
        Preset::BlockFaq,
        Preset::BlockContact,
        Preset::BlockForm,
        Preset::Ticker,
        Preset::Carousel,
        Preset::Slideshow,
        Preset::Navbar,
        Preset::VideoPlayer,
        Preset::ListFilters,
        Preset::Consent,
        Preset::Switch,
        Preset::ThemeSwitch,
        Preset::HoverMedia,
        Preset::ScrollProgress,
        Preset::Reveal,
        Preset::BlockCart,
        Preset::CartAdd,
        Preset::CartBadge,
        Preset::Clock,
        Preset::Pixels,
        Preset::Model,
        Preset::Mview,
        Preset::Toc,
        Preset::HScroll,
        Preset::DragZone,
        Preset::Search,
    ];

    /// Règles de style pour tablette et téléphone (point de rupture le plus large du site) :
    /// (sélecteur, déclarations). Les éléments ajoutés n'en écrivent plus (D-159).
    pub fn narrow_rules(self) -> Rules {
        Vec::new()
    }

    /// Règles de style dont l'élément a besoin (ajoutées si le site ne les a pas) : celles des
    /// blocs prêts à l'emploi. Les autres éléments ont l'allure propre de Revel
    /// (`data-revel-base`, D-159) et aucune classe.
    pub fn rules(self) -> Rules {
        match self.block() {
            Some(b) => b.rules(),
            None => Vec::new(),
        }
    }

    /// Nouveau nœud (identifiants libres dans `site`). Les textes par défaut sont fournis par
    /// l'appelant (traduits dans la langue de l'interface).
    pub fn node(self, site: &Site, text: &str) -> Node {
        if let Some(b) = self.block() {
            return b.node(site);
        }
        // Parties déjà marquées, sans classe : calques ordinaires (D-237).
        if self == Preset::Search {
            return crate::search::node(site, text);
        }
        let n = self.raw_node(site, text);
        self.finish(n)
    }

    /// Élément construit fermé (D-159) : un seul calque, réglé depuis ses réglages.
    pub fn is_widget(self) -> bool {
        matches!(
            self,
            Preset::Switch
                | Preset::ThemeSwitch
                | Preset::Consent
                | Preset::ListFilters
                | Preset::VideoPlayer
                | Preset::Reveal
                | Preset::ScrollProgress
                | Preset::Tabs
                | Preset::Accordion
                | Preset::Ticker
                | Preset::Carousel
                | Preset::Slideshow
                | Preset::Navbar
                | Preset::LocaleSwitch
                | Preset::Model
                | Preset::Toc
                | Preset::Clock
        )
    }

    /// Classes de la construction remplacées par l'allure propre de Revel (D-159) : la racine
    /// reçoit `data-revel-base` (styles de Revel, priorité nulle, voir `revel_render::toolcss`),
    /// ses parties `data-revel-part` ; aucune classe n'est posée, l'utilisateur ajoute les
    /// siennes. Racine d'un élément construit : `data-revel-widget` (fermé).
    fn finish(self, mut n: Node) -> Node {
        let widget = self.is_widget();
        fn walk(n: &mut Node, root: bool, widget: bool, in_part: bool) {
            match n {
                Node::Element {
                    tag,
                    attrs,
                    children,
                    ..
                } => {
                    let class = attrs
                        .iter()
                        .find(|a| a.name == "class")
                        .and_then(|a| a.value.clone())
                        .unwrap_or_default();
                    attrs.retain(|a| a.name != "class");
                    let role = role_of(class.split_whitespace().next().unwrap_or(""));
                    let mut part = false;
                    match role {
                        Some(Role::Base(kind)) if root => attrs.insert(
                            0,
                            Attr {
                                name: revel_model::BASE_ATTR.into(),
                                value: Some(kind.into()),
                                when: None,
                            },
                        ),
                        Some(Role::Part(name)) if widget => {
                            part = true;
                            attrs.insert(
                                0,
                                Attr {
                                    name: revel_model::PART_ATTR.into(),
                                    value: Some(name.into()),
                                    when: None,
                                },
                            );
                        }
                        // Contenu accueilli (diapositive, panneau) ou élément répété : calque
                        // ordinaire.
                        Some(Role::Item) if widget => attrs.insert(
                            0,
                            Attr {
                                name: revel_model::ITEM_ATTR.into(),
                                value: None,
                                when: None,
                            },
                        ),
                        Some(Role::Content | Role::Item) => {}
                        // Élément sans nom dans une partie (dessin d'un bouton…) : partie aussi.
                        _ if widget && !root && (in_part || role.is_none()) => {
                            part = true;
                            attrs.insert(
                                0,
                                Attr {
                                    name: revel_model::PART_ATTR.into(),
                                    value: Some(tag.to_ascii_lowercase()),
                                    when: None,
                                },
                            );
                        }
                        _ => {}
                    }
                    if root && widget {
                        attrs.push(Attr {
                            name: revel_model::WIDGET_ATTR.into(),
                            value: None,
                            when: None,
                        });
                    }
                    // Contenu accueilli : ce qu'il contient reste ordinaire.
                    let inner = widget && role != Some(Role::Content);
                    for c in children {
                        walk(c, false, inner, part);
                    }
                }
                Node::Image(img) => img.class = None,
                Node::Each { children, .. } => {
                    for c in children {
                        walk(c, false, widget, in_part);
                    }
                }
                _ => {}
            }
        }
        walk(&mut n, true, widget, false);
        n
    }

    fn raw_node(self, site: &Site, text: &str) -> Node {
        let mut taken = site.node_ids();
        let mut id = || {
            let i = fresh(&taken);
            taken.insert(i.clone());
            Some(i)
        };
        let el =
            |id: Option<String>, tag: &str, attrs: Vec<Attr>, children: Vec<Node>| Node::Element {
                id,
                tag: tag.into(),
                attrs,
                children,
            };
        let attr = |n: &str, v: &str| Attr {
            name: n.into(),
            value: Some(v.into()),
            when: None,
        };
        let txt = |t: &str| Node::Text { text: t.into() };
        match self {
            // Blocs : traités plus haut.
            Preset::BlockHero
            | Preset::BlockFeatures
            | Preset::BlockTextImage
            | Preset::BlockCta
            | Preset::BlockTestimonial
            | Preset::BlockFaq
            | Preset::BlockContact
            | Preset::BlockForm
            | Preset::BlockCart => el(id(), "section", vec![], vec![]),
            // Recherche : traitée plus haut.
            Preset::Search => crate::search::node(site, text),
            // Produit et prix : textes écrits, ou reliés aux champs d'un contenu (page d'un
            // produit, liste de produits).
            Preset::CartAdd => el(
                id(),
                "button",
                vec![
                    attr("class", "bouton-panier"),
                    attr("type", "button"),
                    Attr {
                        name: "data-revel-cart-add".into(),
                        value: None,
                        when: None,
                    },
                    attr("data-revel-product", "Produit"),
                    attr("data-revel-price", "0"),
                ],
                vec![txt(text)],
            ),
            // Lien vers la page qui porte le panier du site (sinon `/panier/`) ; nom du lien lu
            // par les lecteurs d'écran ; nombre écrit par le script du site.
            Preset::CartBadge => {
                let has_cart = |body: &Vec<Node>| {
                    let mut found = false;
                    revel_model::ids::walk(body, &mut |n| {
                        if let Node::Element { attrs, .. } = n
                            && attrs.iter().any(|a| a.name == "data-revel-cart")
                        {
                            found = true;
                        }
                    });
                    found
                };
                let href = site
                    .pages
                    .iter()
                    .find(|p| has_cart(&p.body))
                    .map(|p| p.path.clone())
                    .unwrap_or_else(|| "/panier/".into());
                el(
                    id(),
                    "a",
                    vec![
                        attr("class", "pastille-panier"),
                        attr("href", &href),
                        attr("aria-label", text),
                    ],
                    vec![
                        icon_node(id(), "panier"),
                        el(
                            id(),
                            "span",
                            vec![Attr {
                                name: "data-revel-cart-count".into(),
                                value: None,
                                when: None,
                            }],
                            vec![txt("0")],
                        ),
                    ],
                )
            }
            // Texte remplacé par l'heure du visiteur ; celui écrit ici sert sans script.
            Preset::Clock => el(
                id(),
                "p",
                vec![attr("class", "horloge"), attr("data-revel-clock", "time")],
                vec![txt("12:00")],
            ),
            Preset::HScroll => {
                let _ = text;
                let items = (1..=4)
                    .map(|_| {
                        Node::Image(revel_model::ImageNode {
                            id: id(),
                            src: "\"\"".into(),
                            alt: Some("\"\"".into()),
                            ..Default::default()
                        })
                    })
                    .collect();
                el(
                    id(),
                    "div",
                    vec![
                        attr("class", "defilement-cote"),
                        attr(revel_model::HSCROLL_ATTR, "snap progress"),
                    ],
                    items,
                )
            }
            Preset::DragZone => {
                // Trois pastilles de texte, à lancer (textes donnés par l'appelant : « A|B|C »).
                let words: Vec<&str> = text.split('|').filter(|t| !t.is_empty()).collect();
                let words = if words.is_empty() {
                    vec!["Drag", "Throw", "Push"]
                } else {
                    words
                };
                let items = words
                    .into_iter()
                    .map(|w| {
                        el(
                            id(),
                            "span",
                            vec![attr("class", "zone-glisser__element")],
                            vec![txt(w)],
                        )
                    })
                    .collect();
                el(
                    id(),
                    "div",
                    vec![
                        attr("class", "zone-glisser"),
                        attr(
                            revel_model::DRAGZONE_ATTR,
                            "elastic=30 momentum collide front tilt=6",
                        ),
                    ],
                    items,
                )
            }
            Preset::Pixels => el(
                id(),
                "div",
                vec![
                    attr("class", "toile-pixels"),
                    attr("data-revel-pixels", "trail size=20"),
                ],
                vec![],
            ),
            Preset::Section => el(id(), "section", vec![], vec![]),
            Preset::Container => el(id(), "div", vec![], vec![]),
            Preset::Heading => el(id(), "h2", vec![], vec![txt(text)]),
            Preset::Paragraph => el(id(), "p", vec![], vec![txt(text)]),
            // Marque de l'outil (D-196) : nom et icône du calque tant qu'aucun champ n'est choisi.
            Preset::CmsField => el(
                id(),
                "p",
                vec![attr(revel_model::BASE_ATTR, "cms-field")],
                vec![txt(text)],
            ),
            // Zones vides (audit M13, D-204) : rien d'attente qui partirait sur le site ; le canevas
            // les montre en cadre pointillé à remplir.
            Preset::SiteHeader => el(id(), "header", vec![attr("class", "site-entete")], vec![]),
            Preset::SiteFooter => el(id(), "footer", vec![attr("class", "site-pied")], vec![]),
            Preset::Link => el(id(), "a", vec![attr("href", "#")], vec![txt(text)]),
            Preset::Button => el(
                id(),
                "a",
                vec![attr("href", "#"), attr("class", "button")],
                vec![txt(text)],
            ),
            // Texte alternatif vide (image décorative) tant qu'il n'est pas écrit : celui du
            // média choisi le remplace (`text` : ignoré, un mot générique n'aide personne).
            Preset::Image => Node::Image(ImageNode {
                id: id(),
                src: "\"\"".into(),
                alt: Some("\"\"".into()),
                ..Default::default()
            }),
            Preset::List => {
                let ul = id();
                let li1 = id();
                let li2 = id();
                el(
                    ul,
                    "ul",
                    vec![],
                    vec![
                        el(li1, "li", vec![], vec![txt(text)]),
                        el(li2, "li", vec![], vec![txt(text)]),
                    ],
                )
            }
            Preset::Grid => {
                let g = id();
                let cells: Vec<Node> = (0..2)
                    .map(|_| el(id(), "div", vec![attr("class", "grille__cellule")], vec![]))
                    .collect();
                el(g, "div", vec![attr("class", "grille")], cells)
            }
            Preset::Columns => {
                let g = id();
                let cols: Vec<Node> = (0..2)
                    .map(|_| el(id(), "div", vec![attr("class", "colonne")], vec![]))
                    .collect();
                el(g, "div", vec![attr("class", "colonnes")], cols)
            }
            Preset::RichText => {
                // `text` : titre, puis paragraphe (une ligne chacun).
                let (title, para) = text.split_once('\n').unwrap_or((text, text));
                let w = id();
                let h = id();
                let p = id();
                let ul = id();
                let li1 = id();
                let li2 = id();
                el(
                    w,
                    "div",
                    vec![attr("class", "texte-riche")],
                    vec![
                        el(h, "h2", vec![], vec![txt(title)]),
                        el(p, "p", vec![], vec![txt(para)]),
                        el(
                            ul,
                            "ul",
                            vec![],
                            vec![
                                el(li1, "li", vec![], vec![txt(para)]),
                                el(li2, "li", vec![], vec![txt(para)]),
                            ],
                        ),
                    ],
                )
            }
            Preset::Video => el(
                id(),
                "video",
                vec![
                    attr("class", "video"),
                    attr("src", ""),
                    Attr {
                        name: "controls".into(),
                        value: None,
                        when: None,
                    },
                    Attr {
                        name: "playsinline".into(),
                        value: None,
                        when: None,
                    },
                    attr("preload", "metadata"),
                ],
                vec![],
            ),
            // Image de dessous, puis image révélée (la dernière) ; halo de 140 px par défaut.
            Preset::Reveal => el(
                id(),
                "div",
                vec![
                    attr("class", "revele"),
                    attr("data-revel-reveal", "spot radius=140 soft=40"),
                ],
                vec![
                    Node::Image(ImageNode {
                        id: id(),
                        src: "\"\"".into(),
                        alt: Some("\"\"".into()),
                        class: Some("\"revele__avant\"".into()),
                        ..Default::default()
                    }),
                    Node::Image(ImageNode {
                        id: id(),
                        src: "\"\"".into(),
                        alt: Some("\"\"".into()),
                        class: Some("\"revele__apres\"".into()),
                        ..Default::default()
                    }),
                ],
            ),
            // Piste (suit le défilement de son conteneur) et remplissage (largeur écrite par le script).
            Preset::ScrollProgress => el(
                id(),
                "div",
                vec![
                    attr("class", "barre-progression"),
                    attr("data-revel-progress", "parent"),
                    attr("aria-hidden", "true"),
                ],
                vec![el(
                    id(),
                    "div",
                    vec![attr("class", "barre-progression__remplissage")],
                    vec![],
                )],
            ),
            // Sans nom : relié à des éléments survolés depuis ses réglages (nom attribué alors).
            Preset::HoverMedia => {
                let flag = |n: &str| Attr {
                    name: n.into(),
                    value: None,
                    when: None,
                };
                el(
                    id(),
                    "video",
                    vec![
                        attr("class", "media-survol"),
                        flag("muted"),
                        flag("playsinline"),
                        flag("loop"),
                        flag("autoplay"),
                        attr("preload", "none"),
                        flag(crate::hover::DISPLAY),
                    ],
                    vec![],
                )
            }
            // `text` : nom d'une icône (`fleche-droite`), sinon l'étoile.
            Preset::Icon => icon_node(
                id(),
                if crate::icons::icon(text.trim()).is_some() {
                    text.trim()
                } else {
                    "etoile"
                },
            ),
            Preset::Tabs => {
                let flag = |n: &str| Attr {
                    name: n.into(),
                    value: None,
                    when: None,
                };
                let buttons: Vec<Node> = (1..=2)
                    .map(|n| {
                        el(
                            id(),
                            "button",
                            vec![
                                attr("class", "onglet"),
                                attr("type", "button"),
                                flag("data-revel-tab"),
                            ],
                            vec![txt(&format!("{text} {n}"))],
                        )
                    })
                    .collect();
                let mut kids = vec![el(
                    id(),
                    "div",
                    vec![attr("class", "onglets__liste"), attr("role", "tablist")],
                    buttons,
                )];
                for n in 1..=2 {
                    kids.push(el(
                        id(),
                        "div",
                        vec![attr("class", "onglets__panneau"), flag("data-revel-panel")],
                        vec![el(id(), "p", vec![], vec![txt(&format!("{text} {n}"))])],
                    ));
                }
                el(
                    id(),
                    "div",
                    vec![attr("class", "onglets"), flag("data-revel-tabs")],
                    kids,
                )
            }
            // `text` : « Sommaire|Titre de partie » (nom du sommaire, texte du lien modèle).
            Preset::Toc => {
                let mut parts = text.split('|');
                let label = parts.next().filter(|t| !t.is_empty()).unwrap_or("Sommaire");
                let link = parts.next().unwrap_or(label);
                el(
                    id(),
                    "nav",
                    vec![
                        attr("class", "sommaire"),
                        attr("aria-label", label),
                        attr("data-revel-toc", "h2"),
                    ],
                    vec![el(
                        id(),
                        "ol",
                        vec![attr("class", "sommaire__liste")],
                        vec![el(
                            id(),
                            "li",
                            vec![attr("class", "sommaire__element")],
                            vec![el(
                                id(),
                                "a",
                                vec![attr("class", "sommaire__lien"), attr("href", "#")],
                                vec![txt(link)],
                            )],
                        )],
                    )],
                )
            }
            // Accordéon (D-176) : groupe fermé de volets `details` ; chaque volet a son titre
            // (texte et icône d'ouverture) et son contenu, calques ordinaires.
            Preset::Accordion => {
                // `text` : « Question|Réponse ».
                let (title, body) = text.split_once('|').unwrap_or((text, text));
                let rows: Vec<Node> = (1..=3)
                    .map(|n| {
                        el(
                            id(),
                            "details",
                            vec![attr("class", "accordeon__volet")],
                            vec![
                                el(
                                    id(),
                                    "summary",
                                    vec![attr("class", "accordeon__titre")],
                                    vec![
                                        el(
                                            id(),
                                            "span",
                                            vec![attr("class", "accordeon__nom")],
                                            vec![txt(&format!("{title} {n}"))],
                                        ),
                                        icon_node(id(), "chevron-bas"),
                                    ],
                                ),
                                el(
                                    id(),
                                    "div",
                                    vec![attr("class", "accordeon__contenu")],
                                    vec![el(id(), "p", vec![], vec![txt(body)])],
                                ),
                            ],
                        )
                    })
                    .collect();
                el(
                    id(),
                    "div",
                    vec![
                        attr("class", "accordeons"),
                        Attr {
                            name: "data-revel-accordion".into(),
                            value: None,
                            when: None,
                        },
                    ],
                    rows,
                )
            }
            Preset::Lottie => el(
                id(),
                "div",
                vec![
                    attr("class", "lottie"),
                    attr("data-lottie", ""),
                    attr("data-lottie-play", "auto"),
                    Attr {
                        name: "data-lottie-loop".into(),
                        value: None,
                        when: None,
                    },
                ],
                vec![],
            ),
            Preset::Model => {
                // `text` : « Recadrer|Plein écran » (noms des boutons).
                let mut names = text.split('|');
                let reset = names.next().unwrap_or("Recadrer");
                let full = names.next().unwrap_or(reset);
                let bar = id();
                let buttons = [("reset", reset), ("fullscreen", full)]
                    .into_iter()
                    .map(|(cmd, label)| {
                        let (b, svg, path) = (id(), id(), id());
                        let mut n = model_button(cmd, label, [b, svg, path]);
                        if let Node::Element { attrs, .. } = &mut n {
                            attrs.retain(|a| a.name != revel_model::PART_ATTR);
                            attrs.insert(0, attr("class", "modele-3d__bouton"));
                        }
                        strip_parts(&mut n);
                        n
                    })
                    .collect();
                el(
                    id(),
                    "div",
                    vec![
                        attr("class", "modele-3d"),
                        attr("data-model", ""),
                        attr("data-model-pitch", "15"),
                        attr("data-model-shadow", "0.5"),
                    ],
                    vec![el(
                        bar,
                        "div",
                        vec![attr("class", "modele-3d__commandes")],
                        buttons,
                    )],
                )
            }
            Preset::Mview => el(
                id(),
                "div",
                vec![
                    attr("class", "scene-marmoset"),
                    attr("data-mview", ""),
                    Attr {
                        name: "data-mview-autostart".into(),
                        value: None,
                        when: None,
                    },
                    // Fond transparent par défaut, comme un modèle GLB / glTF.
                    Attr {
                        name: "data-mview-transparent".into(),
                        value: None,
                        when: None,
                    },
                ],
                vec![],
            ),
            Preset::Embed => el(
                id(),
                "div",
                vec![attr("class", "code-html")],
                vec![Node::Html {
                    html: format!("<p>{}</p>", html_escape(text)),
                }],
            ),
            Preset::Switch | Preset::ThemeSwitch => {
                // `text` : « Libellé|On|Off » (thème : « Thème|Sombre|Clair »).
                let theme = self == Preset::ThemeSwitch;
                let mut parts = text.split('|');
                let label = parts.next().unwrap_or(text).to_string();
                let on = parts
                    .next()
                    .unwrap_or(if theme { "Dark" } else { "On" })
                    .to_string();
                let off = parts
                    .next()
                    .unwrap_or(if theme { "Light" } else { "Off" })
                    .to_string();
                el(
                    id(),
                    "button",
                    vec![
                        attr("type", "button"),
                        attr("class", "interrupteur"),
                        attr("data-revel-switch", if theme { "theme" } else { "music" }),
                    ],
                    vec![
                        el(
                            id(),
                            "span",
                            vec![attr("class", "interrupteur__libelle")],
                            vec![txt(&label)],
                        ),
                        el(
                            id(),
                            "span",
                            vec![
                                attr("class", "interrupteur__etat"),
                                attr("data-revel-switch-text", &format!("{on}|{off}")),
                            ],
                            vec![txt(&on)],
                        ),
                    ],
                )
            }
            Preset::Consent => {
                // `text` : « Message|Refuser|Accepter ».
                let mut parts = text.split('|');
                let message = parts.next().unwrap_or(text).to_string();
                let refuse = parts.next().unwrap_or("Refuser").to_string();
                let accept = parts.next().unwrap_or("Accepter").to_string();
                el(
                    id(),
                    "div",
                    vec![
                        attr("class", "consentement"),
                        attr("role", "dialog"),
                        attr("data-revel-consent", ""),
                    ],
                    vec![
                        el(id(), "p", vec![], vec![txt(&message)]),
                        el(
                            id(),
                            "div",
                            vec![attr("class", "consentement__actions")],
                            vec![
                                el(
                                    id(),
                                    "button",
                                    vec![
                                        attr("type", "button"),
                                        attr("data-revel-consent-choice", "refuse"),
                                    ],
                                    vec![txt(&refuse)],
                                ),
                                el(
                                    id(),
                                    "button",
                                    vec![
                                        attr("type", "button"),
                                        attr("data-revel-consent-choice", "accept"),
                                    ],
                                    vec![txt(&accept)],
                                ),
                            ],
                        ),
                    ],
                )
            }
            Preset::ListFilters => {
                // `text` : « Tout|Option 1|Option 2 ».
                let mut parts = text.split('|');
                let all = parts.next().unwrap_or(text).to_string();
                let rest: Vec<String> = parts.map(str::to_string).collect();
                let rest = if rest.is_empty() {
                    vec!["1".to_string(), "2".to_string()]
                } else {
                    rest
                };
                let mut buttons = vec![el(
                    id(),
                    "button",
                    vec![
                        attr("class", "filtre"),
                        attr("type", "button"),
                        attr("data-revel-filter", ""),
                    ],
                    vec![txt(&all)],
                )];
                for (i, label) in rest.iter().enumerate() {
                    buttons.push(el(
                        id(),
                        "button",
                        vec![
                            attr("class", "filtre"),
                            attr("type", "button"),
                            attr("data-revel-filter", &format!("option-{}", i + 1)),
                        ],
                        vec![txt(label)],
                    ));
                }
                el(
                    id(),
                    "div",
                    vec![
                        attr("class", "filtres"),
                        attr("data-revel-filters", "filtre"),
                    ],
                    buttons,
                )
            }
            Preset::VideoPlayer => {
                let flag = |n: &str| Attr {
                    name: n.into(),
                    value: None,
                    when: None,
                };
                let (fig, btn, img, icon, svg, path) = (id(), id(), id(), id(), id(), id());
                el(
                    fig,
                    "figure",
                    vec![attr("class", "lecteur"), attr("data-revel-video", "")],
                    vec![el(
                        btn,
                        "button",
                        vec![
                            attr("class", "lecteur__couverture"),
                            attr("type", "button"),
                            attr("aria-label", text),
                            flag("data-revel-play"),
                        ],
                        vec![
                            Node::Image(ImageNode {
                                id: img,
                                src: "\"\"".into(),
                                alt: Some("\"\"".into()),
                                class: Some("\"lecteur__image\"".into()),
                                ..Default::default()
                            }),
                            el(
                                icon,
                                "span",
                                vec![
                                    attr("class", "lecteur__bouton"),
                                    attr("aria-hidden", "true"),
                                ],
                                vec![el(
                                    svg,
                                    "svg",
                                    vec![attr("viewBox", "0 0 24 24")],
                                    vec![el(
                                        path,
                                        "path",
                                        vec![
                                            attr("d", "M8 5v14l11-7z"),
                                            attr("fill", "currentColor"),
                                        ],
                                        vec![],
                                    )],
                                )],
                            ),
                        ],
                    )],
                )
            }
            Preset::Ticker => {
                // Images vides (D-177) : l'icône d'image du canevas, pas de texte « Élément 1 ».
                let _ = text;
                let items = (1..=4)
                    .map(|_| {
                        Node::Image(revel_model::ImageNode {
                            id: id(),
                            src: "\"\"".into(),
                            alt: Some("\"\"".into()),
                            ..Default::default()
                        })
                    })
                    .collect();
                el(
                    id(),
                    "div",
                    vec![
                        attr("class", "defilement"),
                        attr("data-revel-loop", "ticker speed=60 pause"),
                    ],
                    items,
                )
            }
            Preset::Carousel | Preset::Slideshow => {
                // Carrousel (D-174) : images dans la piste (vides : l'icône image du canevas),
                // commandes toutes présentes, montrées ou cachées depuis le panneau (`hidden`).
                // `text` : « Précédente|Suivante|Titre ».
                let mut parts = text.split('|');
                let prev = parts.next().filter(|t| !t.is_empty()).unwrap_or("←");
                let next = parts.next().unwrap_or("→");
                let title = parts.next().unwrap_or("");
                let carousel = self == Preset::Carousel;
                let flag = |n: &str| Attr {
                    name: n.into(),
                    value: None,
                    when: None,
                };
                let slides: Vec<Node> = (0..3)
                    .map(|_| {
                        Node::Image(revel_model::ImageNode {
                            id: id(),
                            src: "\"\"".into(),
                            alt: Some("\"\"".into()),
                            ..Default::default()
                        })
                    })
                    .collect();
                let mut button = |flag_name: &str, label: &str, icon: &str| {
                    el(
                        id(),
                        "button",
                        vec![
                            attr("class", "carrousel__fleche"),
                            attr("type", "button"),
                            attr("aria-label", label),
                            flag(flag_name),
                        ],
                        vec![icon_node(id(), icon)],
                    )
                };
                let (b_prev, b_next) = (
                    button("data-revel-prev", prev, "chevron-gauche"),
                    button("data-revel-next", next, "chevron-droite"),
                );
                let hidden = |mut attrs: Vec<Attr>, hide: bool| {
                    if hide {
                        attrs.push(flag("hidden"));
                    }
                    attrs
                };
                let controls = vec![
                    el(
                        id(),
                        "h2",
                        hidden(vec![attr("class", "carrousel__titre")], true),
                        vec![txt(title)],
                    ),
                    b_prev,
                    el(
                        id(),
                        "p",
                        hidden(
                            vec![
                                attr("class", "carrousel__compteur"),
                                flag("data-revel-count"),
                            ],
                            !carousel,
                        ),
                        vec![],
                    ),
                    el(
                        id(),
                        "div",
                        hidden(
                            vec![attr("class", "carrousel__points"), flag("data-revel-dots")],
                            carousel,
                        ),
                        vec![],
                    ),
                    b_next,
                ];
                el(
                    id(),
                    "div",
                    vec![
                        attr("class", "carrousel"),
                        attr(
                            "data-revel-slider",
                            if carousel { "" } else { "autoplay=5 loop" },
                        ),
                        attr("data-revel-controls", "bottom"),
                    ],
                    vec![
                        el(
                            id(),
                            "div",
                            vec![attr("class", "carrousel__piste"), flag("data-revel-track")],
                            slides,
                        ),
                        el(
                            id(),
                            "div",
                            vec![attr("class", "carrousel__commandes")],
                            controls,
                        ),
                    ],
                )
            }
            Preset::Navbar => {
                // `text` : « Marque|Menu|Accueil|À propos|Contact ».
                let parts: Vec<&str> = text.split('|').collect();
                let get = |i: usize, d: &'static str| parts.get(i).copied().unwrap_or(d);
                let links = (2..parts.len().max(5))
                    .map(|i| {
                        el(
                            id(),
                            "a",
                            vec![attr("class", "barre-nav__lien"), attr("href", "/")],
                            vec![txt(get(i, "Lien"))],
                        )
                    })
                    .collect();
                el(
                    id(),
                    "nav",
                    vec![attr("class", "barre-nav")],
                    vec![
                        el(
                            id(),
                            "a",
                            vec![attr("class", "barre-nav__marque"), attr("href", "/")],
                            vec![txt(get(0, "Marque"))],
                        ),
                        el(
                            id(),
                            "button",
                            vec![
                                attr("class", "barre-nav__bouton"),
                                attr("type", "button"),
                                attr("aria-expanded", "false"),
                                attr("aria-label", get(1, "Menu")),
                                attr("data-revel-on", "click class:is-open parent"),
                            ],
                            vec![icon_node(id(), "menu")],
                        ),
                        el(id(), "div", vec![attr("class", "barre-nav__menu")], links),
                    ],
                )
            }
            Preset::LocaleSwitch => {
                // `text` : nom du menu pour les lecteurs d'écran (« Langues »).
                let nav = id();
                let each = id();
                let a = id();
                el(
                    nav,
                    "nav",
                    vec![attr("class", "langues"), attr("aria-label", text)],
                    vec![Node::Each {
                        id: each,
                        expr: "locales".into(),
                        item: "l".into(),
                        children: vec![el(
                            a,
                            "a",
                            vec![
                                attr("class", "langue"),
                                attr("href", "{{ l.url }}"),
                                attr("hreflang", "{{ l.code }}"),
                                attr("lang", "{{ l.code }}"),
                                Attr {
                                    name: "aria-current".into(),
                                    value: Some("page".into()),
                                    when: Some("l.current".into()),
                                },
                            ],
                            vec![Node::Out {
                                expr: "l.name".into(),
                            }],
                        )],
                        empty: vec![],
                    }],
                )
            }
            Preset::PrevNext => {
                let col = site
                    .collections
                    .iter()
                    .find(|c| c.path.is_some())
                    .or(site.collections.first())
                    .map(|c| c.id.clone())
                    .unwrap_or_else(|| "all".into());
                prev_next_raw(&mut id, &col, text)
            }
            Preset::CollectionList => {
                let col = site
                    .collections
                    .first()
                    .map(|c| c.id.clone())
                    .unwrap_or_else(|| "all".into());
                let q = crate::collection::Query {
                    collection: col,
                    ..Default::default()
                };
                let w = id();
                let each = id();
                let card = id();
                let h = id();
                let a = id();
                el(
                    w,
                    "div",
                    vec![attr("class", "liste-collection")],
                    vec![Node::Each {
                        id: each,
                        expr: q.to_expr(),
                        item: "item".into(),
                        children: vec![el(
                            card,
                            "article",
                            vec![attr("class", "liste-collection__element")],
                            vec![
                                el(
                                    h,
                                    "h3",
                                    vec![],
                                    vec![Node::Out {
                                        expr: "item.data.title".into(),
                                    }],
                                ),
                                el(
                                    a,
                                    "a",
                                    vec![attr("href", "{{ item.url }}")],
                                    vec![txt(text)],
                                ),
                            ],
                        )],
                        empty: vec![],
                    }],
                )
            }
        }
    }
}

/// Bloc « Previous / Next » (D-218) : boucle sur le contenu voisin (un seul, ou aucun aux
/// extrémités), lien vers sa page avec un libellé et son titre. `text` : libellé (« Next »).
fn prev_next_raw(id: &mut dyn FnMut() -> Option<String>, collection: &str, text: &str) -> Node {
    let el = |id: Option<String>, tag: &str, class: &str, children: Vec<Node>| Node::Element {
        id,
        tag: tag.into(),
        attrs: vec![Attr {
            name: "class".into(),
            value: Some(class.into()),
            when: None,
        }],
        children,
    };
    let q = crate::collection::Query {
        collection: collection.to_string(),
        neighbor: Some(crate::collection::Neighbor {
            next: true,
            wrap: false,
        }),
        ..Default::default()
    };
    let (w, each, a, l, t) = (id(), id(), id(), id(), id());
    let mut link = el(
        a,
        "a",
        "voisin__lien",
        vec![
            el(
                l,
                "span",
                "voisin__libelle",
                vec![Node::Text { text: text.into() }],
            ),
            el(
                t,
                "span",
                "voisin__titre",
                vec![Node::Out {
                    expr: "item.data.title".into(),
                }],
            ),
        ],
    );
    if let Node::Element { attrs, .. } = &mut link {
        attrs.push(Attr {
            name: "href".into(),
            value: Some("{{ item.url }}".into()),
            when: None,
        });
    }
    el(
        w,
        "div",
        "voisin",
        vec![Node::Each {
            id: each,
            expr: q.to_expr(),
            item: "item".into(),
            children: vec![link],
            empty: vec![],
        }],
    )
}

/// Bloc « Previous / Next » pour la collection `collection` (celle des pages du gabarit où il
/// est posé), identifiants libres dans `site`.
pub fn prev_next(site: &Site, collection: &str, text: &str) -> Node {
    let mut taken = site.node_ids();
    let mut id = || {
        let i = fresh(&taken);
        taken.insert(i.clone());
        Some(i)
    };
    let n = prev_next_raw(&mut id, collection, text);
    Preset::PrevNext.finish(n)
}

/// Place d'un élément d'une construction, d'après la classe qu'elle lui donnait.
#[derive(Clone, Copy, PartialEq)]
enum Role {
    /// Racine : allure propre de Revel (`data-revel-base`).
    Base(&'static str),
    /// Partie de l'élément construit (`data-revel-part`).
    Part(&'static str),
    /// Contenu accueilli (diapositive, panneau, lien du menu) : calque ordinaire.
    Content,
    /// Élément répété de l'outil (volet d'un accordéon) : calque ordinaire, dont les parties
    /// restent des parties de l'outil.
    Item,
}

fn role_of(class: &str) -> Option<Role> {
    use Role::*;
    Some(match class {
        "grille" => Base("grid"),
        "colonnes" => Base("columns"),
        "grille__cellule" | "colonne" => Content,
        "button" => Base("button"),
        "video" => Base("video"),
        "toile-pixels" => Base("pixels"),
        "bouton-panier" => Base("cart-add"),
        "pastille-panier" => Base("cart-badge"),
        "media-survol" => Base("hover-media"),
        "lottie" => Base("lottie"),
        "modele-3d" => Base("model"),
        "modele-3d__commandes" => Part("controls"),
        "modele-3d__bouton" => Part("button"),
        "scene-marmoset" => Base("mview"),
        "code-html" => Base("embed"),
        "liste-collection" => Base("collection"),
        "voisin" => Base("prevnext"),
        "voisin__lien" | "voisin__libelle" | "voisin__titre" => Content,
        "liste-collection__element" => Content,
        "revele" => Base("reveal"),
        "barre-progression" => Base("progress"),
        "barre-progression__remplissage" => Part("fill"),
        "onglets" => Base("tabs"),
        "onglets__liste" => Part("tablist"),
        "onglet" => Part("tab"),
        "onglets__panneau" => Content,
        "horloge" => Base("clock"),
        "defilement-cote" => Base("hscroll"),
        "zone-glisser" => Base("dragzone"),
        "zone-glisser__element" => Content,
        "sommaire" => Base("toc"),
        "sommaire__liste" => Part("list"),
        "sommaire__element" => Part("item"),
        "sommaire__lien" => Part("link"),
        "accordeon" => Base("accordion"),
        "accordeons" => Base("accordion-group"),
        "accordeon__volet" => Item,
        "accordeon__titre" => Part("summary"),
        "accordeon__nom" => Part("name"),
        "accordeon__contenu" => Content,
        "interrupteur" => Base("switch"),
        "interrupteur__libelle" => Part("label"),
        "interrupteur__etat" => Part("state"),
        "consentement" => Base("consent"),
        "consentement__actions" => Part("actions"),
        "filtres" => Base("filters"),
        "filtre" => Part("filter"),
        "lecteur" => Base("video-player"),
        "lecteur__couverture" => Part("cover"),
        "lecteur__bouton" => Part("play"),
        "defilement" => Base("ticker"),
        "defilement__element" => Content,
        "carrousel" => Base("carousel"),
        "diaporama" => Base("slideshow"),
        "carrousel__piste" | "diaporama__piste" => Part("track"),
        "carrousel__diapo" | "diaporama__diapo" => Content,
        "carrousel__commandes" | "diaporama__commandes" => Part("controls"),
        "carrousel__fleche" | "diaporama__fleche" => Part("arrow"),
        "carrousel__compteur" => Part("count"),
        "carrousel__points" => Part("dots"),
        "carrousel__titre" => Part("title"),
        "diaporama__points" => Part("dots"),
        "barre-nav" => Base("navbar"),
        "barre-nav__marque" | "barre-nav__lien" => Content,
        "barre-nav__menu" => Part("menu"),
        "barre-nav__bouton" => Part("toggle"),
        "langues" => Base("locales"),
        "langue" => Part("link"),
        _ => return None,
    })
}

/// Dessin des boutons d'un modèle 3D (D-160), au trait (viewBox 24).
fn model_icon(cmd: &str) -> &'static str {
    match cmd {
        "reset" => "M3 12a9 9 0 1 0 2.6-6.4M3 4v5h5",
        "fullscreen" => "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5",
        "rotate" => "M21 12a9 9 0 1 1-2.6-6.4M21 4v5h-5",
        "play" => "M8 5v14l11-7z",
        // Calques : trois plans empilés.
        "layers" => "M12 3 3 8l9 5 9-5zM3 12.5l9 5 9-5M3 17l9 5 9-5",
        _ => "",
    }
}

/// Bouton d'un modèle 3D (D-160), partie de l'élément fermé : `cmd` (`reset`, `fullscreen`,
/// `rotate`, `play`, `layers`, `view:<vue>`), `label` (nom lu par les lecteurs d'écran ; texte du bouton
/// pour une vue). Identifiants : bouton, dessin, trait.
pub fn model_button(cmd: &str, label: &str, ids: [Option<String>; 3]) -> Node {
    let [b, svg, path] = ids;
    let a = |n: &str, v: &str| Attr {
        name: n.into(),
        value: Some(v.into()),
        when: None,
    };
    let part = |v: &str| a(revel_model::PART_ATTR, v);
    let d = model_icon(cmd);
    let children = if d.is_empty() {
        vec![Node::Text { text: label.into() }]
    } else {
        let fill = cmd == "play";
        vec![Node::Element {
            id: svg,
            tag: "svg".into(),
            attrs: vec![
                part("svg"),
                a("viewBox", "0 0 24 24"),
                a("fill", "none"),
                a("aria-hidden", "true"),
            ],
            children: vec![Node::Element {
                id: path,
                tag: "path".into(),
                attrs: vec![
                    part("path"),
                    a("d", d),
                    a("fill", if fill { "currentColor" } else { "none" }),
                    a("stroke", if fill { "none" } else { "currentColor" }),
                    a("stroke-width", "2"),
                    a("stroke-linecap", "round"),
                    a("stroke-linejoin", "round"),
                ],
                children: vec![],
            }],
        }]
    };
    let mut attrs = vec![part("button"), a("type", "button"), a("data-model-do", cmd)];
    if !d.is_empty() {
        attrs.push(a("aria-label", label));
        attrs.push(a("title", label));
    }
    Node::Element {
        id: b,
        tag: "button".into(),
        attrs,
        children,
    }
}

/// Retire les marques de partie (nœud repris par `Preset::finish`, qui les pose).
fn strip_parts(n: &mut Node) {
    if let Node::Element {
        attrs, children, ..
    } = n
    {
        attrs.retain(|a| a.name != revel_model::PART_ATTR);
        for c in children {
            strip_parts(c);
        }
    }
}

/// Icône `name` en `<svg>` (dessin au trait, couleur du texte).
pub fn icon_node(id: Option<String>, name: &str) -> Node {
    let a = |n: &str, v: &str| Attr {
        name: n.into(),
        value: Some(v.into()),
        when: None,
    };
    Node::Element {
        id,
        tag: "svg".into(),
        attrs: vec![
            a("class", "icone"),
            a("data-icon", name),
            a("viewBox", "0 0 24 24"),
            a("width", "24"),
            a("height", "24"),
            a("fill", "none"),
            a("stroke", "currentColor"),
            a("stroke-width", "2"),
            a("stroke-linecap", "round"),
            a("stroke-linejoin", "round"),
            a("aria-hidden", "true"),
        ],
        children: vec![Node::Html {
            html: crate::icons::icon(name).unwrap_or_default().to_string(),
        }],
    }
}

fn html_escape(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Identifiant libre pour le design propre d'un contenu : `<gabarit>--<fichier>` (suffixe
/// `-2`, `-3`… si pris).
pub fn own_layout_id(site: &Site, template: &str, file: &str) -> String {
    let base = format!("{template}--{file}");
    let mut id = base.clone();
    let mut n = 2;
    while site.layouts.iter().any(|l| l.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Modèle des pages d'une collection (page de collection de Webflow) : gabarit enfant du
/// gabarit habituel des pages, avec le titre du contenu (`title_field`) et son texte.
/// Identifiant libre `modele-<collection>`.
pub fn collection_template(
    site: &Site,
    collection: &str,
    title_field: &str,
) -> revel_model::Layout {
    let base = format!("modele-{}", collection.replace('_', "-"));
    let mut id = base.clone();
    let mut n = 2;
    while site.layouts.iter().any(|l| l.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    let mut taken = site.node_ids();
    let mut fresh_id = || {
        let i = fresh(&taken);
        taken.insert(i.clone());
        Some(i)
    };
    let class = |v: &str| Attr {
        name: "class".into(),
        value: Some(v.into()),
        when: None,
    };
    let (s, h, c) = (fresh_id(), fresh_id(), fresh_id());
    let body = vec![Node::Element {
        id: s,
        tag: "section".into(),
        attrs: vec![class("section")],
        children: vec![
            Node::Element {
                id: h,
                tag: "h1".into(),
                attrs: vec![],
                children: vec![Node::Out {
                    expr: title_field.into(),
                }],
            },
            Node::Element {
                id: c,
                tag: "div".into(),
                attrs: vec![class("contenu")],
                children: vec![Node::Slot],
            },
        ],
    }];
    revel_model::Layout {
        fields: Vec::new(),
        id,
        parent: usual_layout(site).or_else(|| site.layouts.first().map(|l| l.id.clone())),
        props: Default::default(),
        body,
    }
}

/// Copie du gabarit `from` sous l'identifiant `id` (même parent, mêmes variables), avec de
/// nouveaux identifiants de nœuds.
pub fn layout_copy(site: &Site, from: &str, id: &str) -> Result<revel_model::Layout, EditError> {
    let src = site
        .layout(from)
        .ok_or_else(|| EditError::NotFound(from.to_string()))?;
    let mut taken = site.node_ids();
    let mut body = src.body.clone();
    for n in body.iter_mut() {
        refresh_ids(n, &mut taken);
    }
    Ok(revel_model::Layout {
        fields: Vec::new(),
        id: id.to_string(),
        parent: src.parent.clone(),
        props: src.props.clone(),
        body,
    })
}

/// Adresse libre pour une page : `/<dossier>/<fragment>/` (`-2`, `-3`… si prise).
pub fn free_page_path(site: &Site, folder: &str, slug: &str) -> String {
    let slug = if slug.is_empty() { "page" } else { slug };
    let prefix = match folder.trim_matches('/') {
        "" => "/".to_string(),
        f => format!("/{f}/"),
    };
    let mut path = format!("{prefix}{slug}/");
    let mut n = 2;
    while site.pages.iter().any(|p| p.path == path) {
        path = format!("{prefix}{slug}-{n}/");
        n += 1;
    }
    path
}

pub(crate) fn free_page_id(site: &Site, base: &str) -> String {
    let base = if base.is_empty() { "page" } else { base };
    let mut id = base.to_string();
    let mut n = 2;
    while site.pages.iter().any(|p| p.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Gabarit des pages fixes le plus utilisé (celui d'une nouvelle page).
pub fn usual_layout(site: &Site) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for l in site
        .pages
        .iter()
        .filter(|p| p.path.ends_with('/') || p.path.ends_with(".html"))
        .filter_map(|p| p.layout.clone())
    {
        match counts.iter_mut().find(|(x, _)| *x == l) {
            Some(c) => c.1 += 1,
            None => counts.push((l, 1)),
        }
    }
    counts.into_iter().max_by_key(|c| c.1).map(|c| c.0)
}

/// Gabarit de base pour un site qui n'en a pas : en-tête du document (langue, titre, feuille de
/// style) et emplacement de la page. Les pages créées ensuite n'ont que leur contenu.
pub fn base_layout(site: &Site) -> revel_model::Layout {
    let el = |tag: &str, attrs: Vec<Attr>, children: Vec<Node>| Node::Element {
        id: None,
        tag: tag.into(),
        attrs,
        children,
    };
    let at = |name: &str, value: &str| Attr {
        name: name.into(),
        value: Some(value.into()),
        when: None,
    };
    let sheet = site
        .stylesheet
        .as_ref()
        .map(|s| s.url.clone())
        .unwrap_or_else(|| crate::style::DEFAULT_URL.into());
    let name = site.name.replace('\\', "").replace('"', "'");
    let mut body = vec![
        Node::Html {
            html: "<!doctype html>".into(),
        },
        el(
            "html",
            vec![at("lang", &site.default_locale)],
            vec![
                el(
                    "head",
                    vec![],
                    vec![
                        el("meta", vec![at("charset", "utf-8")], vec![]),
                        el(
                            "meta",
                            vec![
                                at("name", "viewport"),
                                at("content", "width=device-width, initial-scale=1"),
                            ],
                            vec![],
                        ),
                        el(
                            "title",
                            vec![],
                            vec![Node::Out {
                                expr: format!("seo.title if seo and seo.title else \"{name}\""),
                            }],
                        ),
                        el(
                            "link",
                            vec![at("rel", "stylesheet"), at("href", &sheet)],
                            vec![],
                        ),
                    ],
                ),
                el("body", vec![], vec![Node::Slot]),
            ],
        ),
    ];
    let mut taken = site.node_ids();
    for n in body.iter_mut() {
        refresh_ids(n, &mut taken);
    }
    let mut id = "base".to_string();
    let mut k = 2;
    while site.layouts.iter().any(|l| l.id == id) {
        id = format!("base-{k}");
        k += 1;
    }
    revel_model::Layout {
        fields: Vec::new(),
        id,
        parent: None,
        props: Default::default(),
        body,
    }
}

/// Nouvelle page `name` dans le dossier `folder` (chemin d'adresse, `""` : racine) : gabarit le
/// plus utilisé (sinon le premier), titre de référencement, un titre dans une section.
pub fn new_page(site: &Site, name: &str, folder: &str) -> revel_model::Page {
    let slug = revel_model::slugify(name);
    let path = free_page_path(site, folder, &slug);
    let id = free_page_id(site, &path.trim_matches('/').replace('/', "-"));
    let layout = usual_layout(site).or_else(|| site.layouts.first().map(|l| l.id.clone()));
    let mut taken = site.node_ids();
    let heading = Node::Element {
        id: None,
        tag: "h1".into(),
        attrs: vec![],
        children: vec![Node::Text {
            text: name.to_string(),
        }],
    };
    let mut body = match &layout {
        Some(_) => vec![Node::Element {
            id: None,
            tag: "section".into(),
            attrs: vec![Attr {
                name: "class".into(),
                value: Some("section".into()),
                when: None,
            }],
            children: vec![heading],
        }],
        // Sans gabarit : document complet.
        None => vec![
            Node::Html {
                html: "<!doctype html>".into(),
            },
            Node::Element {
                id: None,
                tag: "html".into(),
                attrs: vec![],
                children: vec![
                    Node::Element {
                        id: None,
                        tag: "head".into(),
                        attrs: vec![],
                        children: vec![
                            Node::Element {
                                id: None,
                                tag: "meta".into(),
                                attrs: vec![Attr {
                                    name: "charset".into(),
                                    value: Some("utf-8".into()),
                                    when: None,
                                }],
                                children: vec![],
                            },
                            Node::Element {
                                id: None,
                                tag: "title".into(),
                                attrs: vec![],
                                children: vec![Node::Text {
                                    text: name.to_string(),
                                }],
                            },
                        ],
                    },
                    Node::Element {
                        id: None,
                        tag: "body".into(),
                        attrs: vec![],
                        children: vec![heading],
                    },
                ],
            },
        ],
    };
    for n in body.iter_mut() {
        refresh_ids(n, &mut taken);
    }
    let mut props = std::collections::BTreeMap::new();
    if layout.is_some() {
        props.insert("seo".into(), serde_json::json!({ "title": name }));
    }
    revel_model::Page {
        id,
        path,
        layout,
        props,
        computed: Default::default(),
        body,
        draft: false,
        code: Default::default(),
        name: Some(name.trim().to_string()).filter(|n| !n.is_empty()),
    }
}

/// Copie d'une page (nouveaux identifiants, adresse `…-copie/`, nom « … (copie) »).
pub fn duplicate_page(
    site: &Site,
    id: &str,
    copy_word: &str,
) -> Result<revel_model::Page, EditError> {
    let src = site
        .pages
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| EditError::NotFound(format!("page {id}")))?;
    let mut p = src.clone();
    let mut taken = site.node_ids();
    for n in p.body.iter_mut() {
        refresh_ids(n, &mut taken);
    }
    let trimmed = src.path.trim_end_matches('/');
    let (folder, last) = trimmed.rsplit_once('/').unwrap_or(("", trimmed));
    let last = if last.is_empty() { "accueil" } else { last };
    p.path = free_page_path(
        site,
        folder,
        &format!("{last}-{}", revel_model::slugify(copy_word)),
    );
    p.id = free_page_id(
        site,
        &format!("{}-{}", src.id, revel_model::slugify(copy_word)),
    );
    p.name = Some(format!(
        "{} ({copy_word})",
        src.name.clone().unwrap_or_else(|| last.to_string())
    ));
    Ok(p)
}

// ------------------------------------------------------------------ composants

/// Nombre d'utilisations du composant `id` dans le site (pages, gabarits, composants).
pub fn uses_of(site: &Site, id: &str) -> usize {
    let mut n = 0;
    for (_, _, body) in site.owners() {
        revel_model::ids::walk(body, &mut |x| {
            if matches!(x, Node::Use { component, .. } if component == id) {
                n += 1;
            }
        });
    }
    n
}

/// Identifiant libre pour un nouveau composant nommé `name` (`carte-projet`, `-2`, `-3`…).
pub fn free_component_id(site: &Site, name: &str) -> String {
    let base = match revel_model::slugify(name) {
        s if s.is_empty() => "composant".to_string(),
        s => s,
    };
    let mut id = base.clone();
    let mut n = 2;
    while site.components.iter().any(|c| c.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Copie d'un composant (D-196 : « Copier » puis « Coller » dans le panneau) : nouveaux
/// identifiants, nom « … (copie) ».
pub fn duplicate_component(
    site: &Site,
    id: &str,
    copy_word: &str,
) -> Result<revel_model::Component, EditError> {
    let src = site
        .component(id)
        .ok_or_else(|| EditError::NotFound(format!("composant {id}")))?;
    let mut c = src.clone();
    let mut taken = site.node_ids();
    for n in c.body.iter_mut() {
        refresh_ids(n, &mut taken);
    }
    let name = format!("{} ({copy_word})", src.label());
    c.id = free_component_id(site, &name);
    c.name = Some(name);
    Ok(c)
}

/// Composant vide nommé `name` (D-196 : « Nouveau composant ») : un cadre à remplir.
pub fn empty_component(site: &Site, name: &str) -> revel_model::Component {
    let mut c = revel_model::Component::new(
        free_component_id(site, name),
        vec![Node::Element {
            id: Some(revel_model::ids::fresh(&site.node_ids())),
            tag: "div".into(),
            attrs: Vec::new(),
            children: Vec::new(),
        }],
    );
    c.name = Some(name.trim().to_string()).filter(|n| !n.is_empty());
    c
}

/// Composants utilisés (directement ou non) par le composant `id`, lui compris.
fn reach(site: &Site, id: &str) -> HashSet<String> {
    let mut seen = HashSet::new();
    let mut todo = vec![id.to_string()];
    while let Some(c) = todo.pop() {
        if !seen.insert(c.clone()) {
            continue;
        }
        if let Some(comp) = site.component(&c) {
            revel_model::ids::walk(&comp.body, &mut |x| {
                if let Node::Use { component, .. } = x {
                    todo.push(component.clone());
                }
            });
        }
    }
    seen
}

/// Le composant `component` peut être placé dans l'arbre de `owner` (pas dans lui-même, ni
/// dans un composant qu'il utilise).
pub fn can_use_in(site: &Site, owner: &Owner, component: &str) -> bool {
    match owner {
        Owner::Component(c) => !reach(site, component).contains(c),
        _ => true,
    }
}

/// Crée le composant `id` à partir du nœud `at` : le nœud devient son contenu (mêmes
/// identifiants), une utilisation prend sa place. Renvoie la commande et l'identifiant de
/// l'utilisation.
pub fn make_component(
    site: &Site,
    at: &Target,
    id: &str,
    name: Option<String>,
    use_id: Option<&str>,
) -> Result<(Command, String), EditError> {
    if id.trim().is_empty() || site.components.iter().any(|c| c.id == id) {
        return Err(EditError::DuplicateId(id.to_string()));
    }
    let (parent, index) = address::locate(site, at)?;
    let node = address::node(site, at)?.clone();
    // L'emplacement du contenu d'un gabarit ne peut pas entrer dans un composant.
    let mut has_slot = false;
    revel_model::ids::walk(std::slice::from_ref(&node), &mut |x| {
        has_slot |= matches!(x, Node::Slot);
    });
    if has_slot {
        return Err(EditError::WrongKind(at.node.clone()));
    }
    let taken = site.node_ids();
    let use_id = match use_id {
        Some(u) if !u.is_empty() && !taken.contains(u) => u.to_string(),
        _ => fresh(&taken),
    };
    let component = revel_model::Component {
        id: id.to_string(),
        name: name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
        props: Vec::new(),
        variants: Vec::new(),
        label_from: Vec::new(),
        body: vec![node],
    };
    Ok((
        Command::Batch {
            commands: vec![
                Command::Remove { at: at.clone() },
                Command::AddComponent {
                    component,
                    index: None,
                },
                Command::Insert {
                    parent,
                    index,
                    node: Node::Use {
                        id: Some(use_id.clone()),
                        component: id.to_string(),
                        args: Default::default(),
                        variant: None,
                        attrs: Vec::new(),
                        children: Vec::new(),
                    },
                },
            ],
        },
        use_id,
    ))
}

/// Le texte `expr` mentionne la variable `name` (mot entier, pas un attribut `x.name`).
fn mentions(expr: &str, name: &str) -> bool {
    let b = expr.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    expr.match_indices(name).any(|(i, _)| {
        let before = i.checked_sub(1).map(|j| b[j]);
        let after = b.get(i + name.len()).copied();
        !before.is_some_and(|c| word(c) || c == b'.') && !after.is_some_and(word)
    })
}

/// Variable `name` remplacée par `expr` (ou le texte `lit`) dans un attribut ; vrai si elle y
/// reste nommée ailleurs (expression plus large).
fn subst_attr(a: &mut Attr, name: &str, expr: &str, lit: Option<&str>) -> bool {
    let mut rest = false;
    if let Some(v) = a.value.as_mut() {
        if only_var(v, name) {
            *v = match lit {
                Some(t) => t.to_string(),
                None => format!("{{{{ {expr} }}}}"),
            };
        } else {
            rest |= v.contains("{{") && mentions(v, name);
        }
    }
    if let Some(w) = a.when.as_mut() {
        if w.trim() == name {
            *w = expr.to_string();
        } else {
            rest |= mentions(w, name);
        }
    }
    rest
}

/// `{{ name }}` seul (espaces de bord permis).
fn only_var(text: &str, name: &str) -> bool {
    text.trim()
        .strip_prefix("{{")
        .and_then(|t| t.strip_suffix("}}"))
        .is_some_and(|t| t.trim() == name)
}

/// Valeur d'une propriété pour une utilisation : son expression, sinon la valeur par défaut
/// écrite en expression.
fn prop_expr(
    p: &revel_model::PropDef,
    args: &std::collections::BTreeMap<String, String>,
) -> String {
    if let Some(e) = args.get(&p.name) {
        return e.clone();
    }
    match &p.default {
        Some(serde_json::Value::String(s)) => crate::canvas::quote(s),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(v @ serde_json::Value::Number(_)) => v.to_string(),
        Some(v) => v.to_string(),
        None if p.kind == revel_model::PropKind::Switch => "false".into(),
        None if p.kind == revel_model::PropKind::List => "[]".into(),
        None => "\"\"".into(),
    }
}

/// Remplace dans `nodes` les usages directs de la propriété `name` par sa valeur `expr`
/// (texte écrit si c'est un texte littéral) ; renvoie `true` s'il reste des usages indirects.
fn substitute(nodes: &mut Vec<Node>, name: &str, expr: &str) -> bool {
    let lit = crate::canvas::literal(expr);
    let mut rest = false;
    let mut i = 0;
    while i < nodes.len() {
        // Condition sur la propriété avec une valeur connue : branche gardée à la place.
        // `not x` : branche inverse.
        let negated = |c: &str| {
            c.trim()
                .strip_prefix("not ")
                .is_some_and(|x| x.trim() == name)
        };
        if let Node::If {
            cond,
            then,
            otherwise,
            ..
        } = &nodes[i]
            && (cond.trim() == name || negated(cond))
            && matches!(expr.trim(), "true" | "false")
        {
            let truth = (expr.trim() == "true") != negated(cond);
            let keep = if truth {
                then.clone()
            } else {
                otherwise.clone()
            };
            // Les nœuds gardés sont examinés à leur tour.
            nodes.splice(i..=i, keep);
            continue;
        }
        let n = &mut nodes[i];
        match n {
            Node::Out { expr: e } if e.trim() == name => {
                *n = match &lit {
                    Some(t) => Node::Text { text: t.clone() },
                    None => Node::Out {
                        expr: expr.to_string(),
                    },
                };
            }
            Node::Out { expr: e } | Node::Set { expr: e, .. } => rest |= mentions(e, name),
            Node::If { cond, .. } => {
                if cond.trim() == name {
                    *cond = expr.to_string();
                } else if negated(cond) {
                    *cond = format!("not ({expr})");
                } else {
                    rest |= mentions(cond, name);
                }
            }
            Node::Each { expr: e, .. } => {
                if e.trim() == name {
                    *e = expr.to_string();
                } else {
                    rest |= mentions(e, name);
                }
            }
            Node::Element { attrs, .. } => {
                for a in attrs.iter_mut() {
                    rest |= subst_attr(a, name, expr, lit.as_deref());
                }
            }
            Node::Image(img) => {
                for a in img.attrs.iter_mut() {
                    rest |= subst_attr(a, name, expr, lit.as_deref());
                }
                for f in [
                    Some(&mut img.src),
                    img.alt.as_mut(),
                    img.sizes.as_mut(),
                    img.class.as_mut(),
                    img.ratio.as_mut(),
                    img.loading.as_mut(),
                    img.widths.as_mut(),
                ]
                .into_iter()
                .flatten()
                {
                    if f.trim() == name {
                        *f = expr.to_string();
                    } else {
                        rest |= mentions(f, name);
                    }
                }
            }
            Node::Use { args, .. } => {
                for v in args.values_mut() {
                    if v.trim() == name {
                        *v = expr.to_string();
                    } else {
                        rest |= mentions(v, name);
                    }
                }
            }
            _ => {}
        }
        for list in child_lists_mut(&mut nodes[i]) {
            rest |= substitute(list, name, expr);
        }
        i += 1;
    }
    rest
}

/// Élément emplacement d'un contenu de composant (D-118) : son attribut retiré et, si `own` n'est
/// pas vide, ses enfants remplacés par `own`.
fn fill_slot(nodes: &mut [Node], own: &[Node]) {
    for n in nodes {
        if let Node::Element {
            attrs, children, ..
        } = n
            && attrs.iter().any(|a| a.name == revel_model::SLOT_ATTR)
        {
            attrs.retain(|a| a.name != revel_model::SLOT_ATTR);
            if !own.is_empty() {
                *children = own.to_vec();
            }
            continue;
        }
        if matches!(n, Node::Use { .. }) {
            continue;
        }
        for list in revel_model::ids::child_lists_mut(n) {
            fill_slot(list, own);
        }
    }
}

/// Contenu d'une utilisation du composant `c` : variante et attributs posés sur l'élément
/// racine, contenu propre dans l'emplacement, valeurs des propriétés écrites dedans (une
/// affectation au début si une propriété est lue dans une expression plus complexe). Les
/// identifiants sont ceux du composant.
pub(crate) fn expanded_use(
    c: &revel_model::Component,
    args: &std::collections::BTreeMap<String, String>,
    variant: Option<&str>,
    attrs: &[revel_model::Attr],
    own: &[Node],
) -> Vec<Node> {
    // Variante et attributs de l'utilisation gardés sur l'élément racine.
    let mut body = c
        .patched_body(variant, attrs)
        .unwrap_or_else(|| c.body.clone());
    // Emplacement : le contenu propre de l'utilisation remplace le contenu par défaut.
    fill_slot(&mut body, own);
    let mut sets = Vec::new();
    for p in &c.props {
        let e = prop_expr(p, args);
        if substitute(&mut body, &p.name, &e) {
            sets.push(Node::Set {
                name: p.name.clone(),
                expr: e,
            });
        }
    }
    sets.extend(body);
    sets
}

/// Utilisation de composant remplacée par une copie de son contenu (nouveaux identifiants),
/// les valeurs des propriétés écrites dedans (une affectation au début si une propriété est
/// lue dans une expression plus complexe).
pub fn detach(site: &Site, at: &Target) -> Result<Command, EditError> {
    let (parent, index) = address::locate(site, at)?;
    let Node::Use {
        component,
        args,
        variant,
        attrs,
        children: own,
        ..
    } = address::node(site, at)?
    else {
        return Err(EditError::WrongKind(at.node.clone()));
    };
    let c = site
        .component(component)
        .ok_or_else(|| EditError::NotFound(component.clone()))?;
    let sets = expanded_use(c, args, variant.as_deref(), attrs, own);
    let mut taken = site.node_ids();
    let mut commands = vec![Command::Remove { at: at.clone() }];
    for (i, mut n) in sets.into_iter().enumerate() {
        refresh_ids(&mut n, &mut taken);
        commands.push(Command::Insert {
            parent: parent.clone(),
            index: index + i,
            node: n,
        });
    }
    Ok(Command::Batch { commands })
}

/// Propriété `name` du composant `id` retirée : ses usages reçoivent sa valeur par défaut (texte
/// écrit, condition résolue), les utilisations perdent leur valeur.
pub fn remove_prop(site: &Site, id: &str, name: &str) -> Result<Command, EditError> {
    let c = site
        .component(id)
        .ok_or_else(|| EditError::NotFound(id.to_string()))?;
    let p = c
        .prop(name)
        .ok_or_else(|| EditError::NotFound(format!("propriété {name}")))?;
    let mut body = c.body.clone();
    substitute(&mut body, name, &prop_expr(p, &Default::default()));
    let mut commands = vec![
        Command::SetComponentBody {
            id: id.to_string(),
            body,
        },
        Command::SetComponentProps {
            id: id.to_string(),
            props: c.props.iter().filter(|p| p.name != name).cloned().collect(),
        },
    ];
    for (kind, owner, nodes) in site.owners() {
        revel_model::ids::walk(nodes, &mut |n| {
            if let Node::Use {
                id: Some(uid),
                component,
                args,
                ..
            } = n
                && component == id
                && args.contains_key(name)
            {
                let owner = match kind {
                    revel_model::ids::OwnerKind::Page => Owner::Page(owner.to_string()),
                    revel_model::ids::OwnerKind::Layout => Owner::Layout(owner.to_string()),
                    revel_model::ids::OwnerKind::Component => Owner::Component(owner.to_string()),
                };
                commands.push(Command::SetUseArg {
                    at: Target {
                        owner,
                        node: uid.clone(),
                    },
                    name: name.to_string(),
                    value: None,
                });
            }
        });
    }
    Ok(Command::Batch { commands })
}

/// Propriété `name` du gabarit `id` retirée : ses usages dans le gabarit reçoivent sa valeur
/// par défaut (texte écrit, condition résolue), les pages qui lui donnaient une valeur la perdent.
pub fn remove_layout_field(site: &Site, id: &str, name: &str) -> Result<Command, EditError> {
    let l = site
        .layouts
        .iter()
        .find(|l| l.id == id)
        .ok_or_else(|| EditError::NotFound(format!("gabarit {id}")))?;
    let p = l
        .field(name)
        .ok_or_else(|| EditError::NotFound(format!("propriété {name}")))?;
    let mut body = l.body.clone();
    substitute(&mut body, name, &prop_expr(p, &Default::default()));
    let mut commands = vec![
        Command::SetLayoutBody {
            id: id.to_string(),
            body,
        },
        Command::SetLayoutFields {
            id: id.to_string(),
            fields: l
                .fields
                .iter()
                .filter(|p| p.name != name)
                .cloned()
                .collect(),
        },
    ];
    // Pages dont un gabarit de la chaîne est `id`.
    for page in &site.pages {
        let mut cur = page.layout.clone();
        let mut hops = 0;
        let mut uses = false;
        while let Some(lid) = cur {
            if lid == id {
                uses = true;
                break;
            }
            hops += 1;
            if hops > 32 {
                break;
            }
            cur = site
                .layouts
                .iter()
                .find(|x| x.id == lid)
                .and_then(|x| x.parent.clone());
        }
        if uses && page.props.contains_key(name) {
            commands.push(Command::SetPageProp {
                page: page.id.clone(),
                key: name.to_string(),
                value: None,
            });
        }
    }
    Ok(Command::Batch { commands })
}

/// Nom libre parmi des propriétés (`texte`, `texte_2`…).
pub fn free_name(props: &[revel_model::PropDef], base: &str) -> String {
    let mut name = base.to_string();
    let mut n = 2;
    while props.iter().any(|p| p.name == name) {
        name = format!("{base}_{n}");
        n += 1;
    }
    name
}

/// Nom libre pour une nouvelle propriété (`texte`, `texte_2`…).
pub fn free_prop_name(c: &revel_model::Component, base: &str) -> String {
    let mut name = base.to_string();
    let mut n = 2;
    while c.prop(&name).is_some() {
        name = format!("{base}_{n}");
        n += 1;
    }
    name
}

/// Emplacement d'un composant (D-118) : élément `data-revel-slot` de son contenu.
pub fn slot_of(c: &revel_model::Component) -> Option<&Node> {
    fn find(nodes: &[Node]) -> Option<&Node> {
        for n in nodes {
            if let Node::Element { attrs, .. } = n
                && attrs.iter().any(|a| a.name == revel_model::SLOT_ATTR)
            {
                return Some(n);
            }
            if matches!(n, Node::Use { .. }) {
                continue;
            }
            for list in revel_model::ids::child_lists(n) {
                if let Some(f) = find(list) {
                    return Some(f);
                }
            }
        }
        None
    }
    find(&c.body)
}

/// Contenu par défaut de l'emplacement copié dans l'utilisation `at` (nouveaux identifiants),
/// pour le modifier à cet endroit seulement.
pub fn customize_slot(site: &Site, at: &Target) -> Result<Command, EditError> {
    let Node::Use {
        component,
        children,
        args,
        ..
    } = address::node(site, at)?
    else {
        return Err(EditError::WrongKind(at.node.clone()));
    };
    let c = site
        .component(component)
        .ok_or_else(|| EditError::NotFound(component.clone()))?;
    let Some(Node::Element {
        children: default, ..
    }) = slot_of(c)
    else {
        return Err(EditError::NotFound(format!(
            "emplacement de « {component} »"
        )));
    };
    // Propriétés lues dans l'emplacement : valeur de cette utilisation écrite à leur place.
    let mut default = default.clone();
    for p in &c.props {
        substitute(&mut default, &p.name, &prop_expr(p, args));
    }
    let parent = Parent {
        owner: at.owner.clone(),
        node: Some(at.node.clone()),
        branch: Branch::Children,
    };
    let mut taken = site.node_ids();
    let start = children.len();
    let commands = default
        .into_iter()
        .enumerate()
        .map(|(i, mut n)| {
            refresh_ids(&mut n, &mut taken);
            Command::Insert {
                parent: parent.clone(),
                index: start + i,
                node: n,
            }
        })
        .collect();
    Ok(Command::Batch { commands })
}

/// Contenu propre de l'utilisation `at` retiré : l'emplacement montre de nouveau le contenu du
/// composant.
pub fn reset_slot(site: &Site, at: &Target) -> Result<Command, EditError> {
    let Node::Use { children, .. } = address::node(site, at)? else {
        return Err(EditError::WrongKind(at.node.clone()));
    };
    let commands = children
        .iter()
        .filter_map(revel_model::ids::node_id)
        .map(|id| Command::Remove {
            at: Target {
                owner: at.owner.clone(),
                node: id.to_string(),
            },
        })
        .collect();
    Ok(Command::Batch { commands })
}

/// L'élément `at` d'un composant devient (ou n'est plus) son emplacement ; un seul emplacement
/// par composant : l'ancien est retiré.
pub fn set_slot(site: &Site, at: &Target, on: bool) -> Result<Command, EditError> {
    let Owner::Component(cid) = &at.owner else {
        return Err(EditError::WrongKind(at.node.clone()));
    };
    let mut commands = Vec::new();
    if on
        && let Some(c) = site.component(cid)
        && let Some(old) = slot_of(c).and_then(revel_model::ids::node_id)
        && old != at.node
    {
        commands.push(Command::RemoveAttr {
            at: Target {
                owner: at.owner.clone(),
                node: old.to_string(),
            },
            name: revel_model::SLOT_ATTR.into(),
        });
    }
    commands.push(if on {
        Command::SetAttr {
            at: at.clone(),
            name: revel_model::SLOT_ATTR.into(),
            value: None,
        }
    } else {
        Command::RemoveAttr {
            at: at.clone(),
            name: revel_model::SLOT_ATTR.into(),
        }
    });
    Ok(Command::Batch { commands })
}

/// Vues de contrôle d'un modèle 3D (D-160), dans l'ordre des boutons.
/// `layers` : toutes les vues à la fois, en bandes obliques nommées.
pub const MODEL_VIEWS: [&str; 7] = [
    "render",
    "albedo",
    "normals",
    "roughness",
    "metalness",
    "wireframe",
    "layers",
];

/// Partie `part` (enfant direct) d'un élément : (index, identifiant, enfants).
fn part_of<'a>(n: &'a Node, part: &str) -> Option<(usize, String, &'a Vec<Node>)> {
    let Node::Element { children, .. } = n else {
        return None;
    };
    children.iter().enumerate().find_map(|(i, c)| match c {
        Node::Element {
            id: Some(id),
            attrs,
            children,
            ..
        } if attrs
            .iter()
            .any(|a| a.name == revel_model::PART_ATTR && a.value.as_deref() == Some(part)) =>
        {
            Some((i, id.clone(), children))
        }
        _ => None,
    })
}

/// Format d'un élément 3D (D-160) : `"model"` (GLB ou glTF, lecteur de Revel) ou `"mview"` (scène
/// Marmoset). Un seul élément « Modèle 3D » ; le format se choisit dans ses réglages.
pub fn model_kind(n: &Node) -> Option<&'static str> {
    let Node::Element { attrs, .. } = n else {
        return None;
    };
    if attrs.iter().any(|a| a.name == "data-mview") {
        Some("mview")
    } else if attrs.iter().any(|a| a.name == "data-model") {
        Some("model")
    } else {
        None
    }
}

/// Format qui lit un fichier d'après son extension (`.mview` : Marmoset ; `.glb`, `.gltf` : Revel).
pub fn model_kind_of_file(url: &str) -> Option<&'static str> {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let ext = path.rsplit_once('.')?.1.to_ascii_lowercase();
    match ext.as_str() {
        "mview" => Some("mview"),
        "glb" | "gltf" => Some("model"),
        _ => None,
    }
}

/// Change le format d'un élément 3D (`to` : `"model"` ou `"mview"`) en gardant l'élément : son
/// identifiant, ses classes et ses autres attributs. Les réglages propres à l'ancien format et
/// ses parties (boutons) sont retirés, ceux du nouveau posés par défaut ; le fichier est gardé
/// s'il convient au nouveau format (`file` : fichier choisi qui impose le changement), l'image
/// d'attente reprise. `text` : noms des boutons d'un modèle (« Recadrer|Plein écran »).
/// `None` si l'élément a déjà ce format (un fichier se pose alors par `SetAttr`).
pub fn model_kind_command(
    site: &Site,
    at: &Target,
    to: &str,
    file: Option<&str>,
    text: &str,
) -> Result<Option<Command>, EditError> {
    let preset = match to {
        "model" => Preset::Model,
        "mview" => Preset::Mview,
        _ => return Ok(None),
    };
    let n = address::node(site, at)?;
    let Some(from) = model_kind(n) else {
        return Err(EditError::NotFound(at.node.clone()));
    };
    if from == to {
        return Ok(None);
    }
    let Node::Element {
        id,
        tag,
        attrs,
        children,
    } = n
    else {
        return Err(EditError::NotFound(at.node.clone()));
    };
    let Node::Element {
        attrs: fresh_attrs,
        children: fresh_children,
        ..
    } = preset.node(site, text)
    else {
        return Err(EditError::NotFound(at.node.clone()));
    };
    let get = |name: &str| {
        attrs
            .iter()
            .find(|a| a.name == name)
            .and_then(|a| a.value.clone())
            .filter(|v| !v.is_empty())
    };
    let (old_file, old_poster) = match from {
        "mview" => (get("data-mview"), get("data-mview-thumbnail")),
        _ => (get("data-model"), get("data-model-poster")),
    };
    let file = file
        .map(str::to_string)
        .or(old_file.filter(|f| model_kind_of_file(f) == Some(to)))
        .unwrap_or_default();
    let (file_attr, poster_attr) = match to {
        "mview" => ("data-mview", "data-mview-thumbnail"),
        _ => ("data-model", "data-model-poster"),
    };
    let own = |name: &str| {
        name.starts_with("data-model")
            || name.starts_with("data-mview")
            || name == revel_model::BASE_ATTR
            || name == revel_model::WIDGET_ATTR
    };
    let mut new_attrs: Vec<Attr> = Vec::new();
    let mut widget = None;
    for a in fresh_attrs {
        if a.name == revel_model::WIDGET_ATTR {
            widget = Some(a);
        } else if a.name == file_attr {
            new_attrs.push(Attr {
                value: Some(file.clone()),
                ..a
            });
        } else {
            new_attrs.push(a);
        }
    }
    if let Some(p) = old_poster {
        new_attrs.push(Attr {
            name: poster_attr.into(),
            value: Some(p),
            when: None,
        });
    }
    // Attributs de l'élément sans lien avec le format (classes, rôle, interactions…).
    let base = new_attrs
        .iter()
        .position(|a| a.name == revel_model::BASE_ATTR)
        .map_or(0, |i| i + 1);
    let keep: Vec<Attr> = attrs.iter().filter(|a| !own(&a.name)).cloned().collect();
    let tail = new_attrs.split_off(base);
    new_attrs.extend(keep);
    new_attrs.extend(tail);
    new_attrs.extend(widget);
    let mut kids: Vec<Node> = children
        .iter()
        .filter(|c| !revel_model::is_part(c))
        .cloned()
        .collect();
    kids.extend(fresh_children);
    let (parent, index) = address::locate(site, at)?;
    Ok(Some(Command::Replace {
        parent,
        index,
        node: Node::Element {
            id: id.clone(),
            tag: tag.clone(),
            attrs: new_attrs,
            children: kids,
        },
    }))
}

/// Bouton `cmd` présent dans un modèle 3D (`views` : barre des vues).
pub fn model_has_button(n: &Node, cmd: &str) -> bool {
    if cmd == "views" {
        return part_of(n, "views").is_some();
    }
    part_of(n, "controls").is_some_and(|(_, _, kids)| {
        kids.iter().any(|k| {
            matches!(k, Node::Element { attrs, .. }
                if attrs.iter().any(|a| a.name == "data-model-do" && a.value.as_deref() == Some(cmd)))
        })
    })
}

/// Ajoute ou retire un bouton d'un modèle 3D (D-160) : `reset`, `fullscreen`, `rotate`,
/// `play`, `layers` dans la barre des commandes (créée au besoin), ou `views` (barre des vues ;
/// `labels` : noms des vues, dans l'ordre de `MODEL_VIEWS`). `None` : rien à changer.
pub fn model_button_command(
    site: &Site,
    at: &Target,
    cmd: &str,
    labels: &[String],
    on: bool,
) -> Result<Option<Command>, EditError> {
    let n = crate::address::node(site, at)?;
    if model_has_button(n, cmd) == on {
        return Ok(None);
    }
    let mut taken = site.node_ids();
    let mut id = || {
        let i = revel_model::ids::fresh(&taken);
        taken.insert(i.clone());
        Some(i)
    };
    let part = |id: Option<String>, name: &str, kids: Vec<Node>| Node::Element {
        id,
        tag: "div".into(),
        attrs: vec![Attr {
            name: revel_model::PART_ATTR.into(),
            value: Some(name.into()),
            when: None,
        }],
        children: kids,
    };
    let Node::Element { children, .. } = n else {
        return Err(EditError::NotFound(at.node.clone()));
    };
    let inside = |id: &str| Parent {
        owner: at.owner.clone(),
        node: Some(id.to_string()),
        branch: Branch::Children,
    };
    if cmd == "views" {
        if !on {
            let (_, vid, _) = part_of(n, "views").expect("présente");
            return Ok(Some(Command::Remove {
                at: Target {
                    owner: at.owner.clone(),
                    node: vid,
                },
            }));
        }
        let pid = id();
        let kids = MODEL_VIEWS
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let label = labels.get(i).map(String::as_str).unwrap_or(v);
                model_button(&format!("view:{v}"), label, [id(), id(), id()])
            })
            .collect();
        return Ok(Some(Command::Insert {
            parent: Parent::of(at, Branch::Children),
            index: children.len(),
            node: part(pid, "views", kids),
        }));
    }
    let label = labels.first().map(String::as_str).unwrap_or(cmd);
    match part_of(n, "controls") {
        Some((_, bar, kids)) if on => Ok(Some(Command::Insert {
            parent: inside(&bar),
            index: kids.len(),
            node: model_button(cmd, label, [id(), id(), id()]),
        })),
        Some((_, _, kids)) => {
            let b = kids.iter().find_map(|k| match k {
                Node::Element {
                    id: Some(bid),
                    attrs,
                    ..
                } if attrs
                    .iter()
                    .any(|a| a.name == "data-model-do" && a.value.as_deref() == Some(cmd)) =>
                {
                    Some(bid.clone())
                }
                _ => None,
            });
            Ok(b.map(|node| Command::Remove {
                at: Target {
                    owner: at.owner.clone(),
                    node,
                },
            }))
        }
        None => {
            let (bar, b) = (id(), model_button(cmd, label, [id(), id(), id()]));
            Ok(Some(Command::Insert {
                parent: Parent::of(at, Branch::Children),
                index: children.len(),
                node: part(bar, "controls", vec![b]),
            }))
        }
    }
}

/// Média d'un élément (D-172) : adresse de la vidéo, image (expression de la source) et image de
/// couverture, repris quand l'outil change de fonction ([`crate::command::Command::ConvertPreset`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Media {
    pub video: Option<String>,
    pub image: Option<String>,
    pub poster: Option<String>,
}

fn attr_value(attrs: &[Attr], name: &str) -> Option<String> {
    attrs
        .iter()
        .find(|a| a.name == name)
        .and_then(|a| a.value.clone())
        .filter(|v| !v.trim().is_empty())
}

/// Média trouvé dans un élément et ses enfants (premier de chaque sorte).
pub fn media_of(n: &Node) -> Media {
    let mut m = Media::default();
    fn walk(n: &Node, m: &mut Media) {
        match n {
            Node::Element {
                tag,
                attrs,
                children,
                ..
            } => {
                if m.video.is_none() {
                    m.video = attr_value(attrs, "data-revel-video")
                        .or_else(|| (tag == "video").then(|| attr_value(attrs, "src")).flatten());
                }
                if m.poster.is_none() && tag == "video" {
                    m.poster = attr_value(attrs, "poster");
                }
                // Image écrite : son adresse, en expression comme celle d'une image optimisée
                // (`"/media/a.jpg"`, `{{ e }}` -> `e`, D-223).
                if m.image.is_none()
                    && tag.eq_ignore_ascii_case("img")
                    && let Some(src) = attr_value(attrs, "src").filter(|s| !s.trim().is_empty())
                {
                    let t = src.trim();
                    m.image = match t.strip_prefix("{{").and_then(|x| x.strip_suffix("}}")) {
                        Some(e) if !e.contains("{{") => Some(e.trim().to_string()),
                        _ if t.contains("{{") || t.contains("{%") => None,
                        _ => Some(crate::canvas::quote(t)),
                    };
                }
                for c in children {
                    walk(c, m);
                }
            }
            Node::Image(img) => {
                if m.image.is_none() && !matches!(img.src.trim(), "" | "\"\"") {
                    m.image = Some(img.src.clone());
                }
            }
            Node::If {
                then, otherwise, ..
            } => {
                for c in then.iter().chain(otherwise) {
                    walk(c, m);
                }
            }
            _ => {}
        }
    }
    walk(n, &mut m);
    m
}

/// Valeur littérale d'une expression de source d'image (`"/media/a.jpg"` -> `/media/a.jpg`) ;
/// `None` pour un champ ou une expression calculée.
fn literal(expr: &str) -> Option<String> {
    let t = expr.trim();
    (t.len() >= 2 && t.starts_with('"') && t.ends_with('"') && !t[1..t.len() - 1].contains('"'))
        .then(|| t[1..t.len() - 1].to_string())
}

/// Média reporté dans la nouvelle forme d'un outil : vidéo, lecteur, image.
pub fn carry_media(n: &mut Node, m: &Media) {
    let image_url = m.image.as_deref().and_then(literal);
    let set = |attrs: &mut Vec<Attr>, name: &str, v: &str| {
        if let Some(a) = attrs.iter_mut().find(|a| a.name == name) {
            a.value = Some(v.to_string());
        } else {
            attrs.push(Attr {
                name: name.into(),
                value: Some(v.into()),
                when: None,
            });
        }
    };
    let mut image_done = false;
    fn walk(
        n: &mut Node,
        m: &Media,
        image_url: &Option<String>,
        image_done: &mut bool,
        set: &dyn Fn(&mut Vec<Attr>, &str, &str),
    ) {
        match n {
            Node::Element {
                tag,
                attrs,
                children,
                ..
            } => {
                if attrs.iter().any(|a| a.name == "data-revel-video") {
                    if let Some(v) = &m.video {
                        set(attrs, "data-revel-video", v);
                    }
                } else if tag == "video" {
                    if let Some(v) = &m.video {
                        set(attrs, "src", v);
                    }
                    if let Some(p) = m.poster.clone().or_else(|| image_url.clone()) {
                        set(attrs, "poster", &p);
                    }
                }
                for c in children {
                    walk(c, m, image_url, image_done, set);
                }
            }
            Node::Image(img) if !*image_done => {
                if let Some(src) = m
                    .image
                    .clone()
                    .or_else(|| m.poster.as_ref().map(|p| format!("{p:?}")))
                {
                    img.src = src;
                }
                *image_done = true;
            }
            _ => {}
        }
    }
    walk(n, m, &image_url, &mut image_done, &set);
}

/// Outil d'un élément à plusieurs fonctions (image, image révélée, vidéo, lecteur, média au
/// survol), comme le choix « Fonction » de l'interface.
pub fn tool_preset(n: &Node) -> Option<Preset> {
    match n {
        Node::Image(_) => Some(Preset::Image),
        Node::Element { tag, attrs, .. } => {
            let has = |name: &str| attrs.iter().any(|a| a.name == name);
            if has("data-revel-reveal") {
                Some(Preset::Reveal)
            } else if has("data-revel-video") {
                Some(Preset::VideoPlayer)
            } else if tag.eq_ignore_ascii_case("img") && !has(crate::hover::DISPLAY) {
                Some(Preset::Image)
            } else if tag.eq_ignore_ascii_case("video") {
                Some(if has(crate::hover::DISPLAY) {
                    Preset::HoverMedia
                } else {
                    Preset::Video
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Ce que l'élément garde quand son outil change de fonction (demande du 12/12/2026 : une image
/// passée en image révélée puis revenue perdait sa taille, son texte alternatif et son action au
/// clic) : classes posées par l'utilisateur, texte alternatif, attributs (interactions, animations,
/// identifiant, nom et masquage du calque…) et réglages de l'image optimisée. Les classes et
/// attributs propres à l'outil restent ceux de la nouvelle forme.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Frame {
    pub classes: Vec<String>,
    /// Texte alternatif, en expression.
    pub alt: Option<String>,
    pub attrs: Vec<Attr>,
    /// Réglages de l'image optimisée (chargement, largeurs, tailles, proportions).
    pub image: Option<ImageNode>,
}

/// Attributs tenus par les outils eux-mêmes (pas repris d'une forme à l'autre).
const TOOL_ATTRS: &[&str] = &[
    "class",
    "src",
    "srcset",
    "alt",
    "sizes",
    "loading",
    "width",
    "height",
    "decoding",
    "poster",
    "muted",
    "playsinline",
    "loop",
    "autoplay",
    "preload",
    "controls",
    "data-revel-reveal",
    "data-revel-video",
    "data-revel-base",
    "data-revel-part",
    "data-revel-widget",
    crate::hover::DISPLAY,
];

/// Classes de toutes les formes d'un outil (racine et parties), pour ne reprendre que celles de
/// l'utilisateur.
pub fn tool_classes(site: &Site, presets: &[Preset]) -> HashSet<String> {
    let mut out = HashSet::new();
    fn walk(n: &Node, out: &mut HashSet<String>) {
        match n {
            Node::Image(img) => {
                if let Some(c) = img.class.as_deref().and_then(literal) {
                    out.extend(c.split_whitespace().map(String::from));
                }
            }
            Node::Element {
                attrs, children, ..
            } => {
                if let Some(c) = attrs.iter().find(|a| a.name == "class") {
                    out.extend(
                        c.value
                            .as_deref()
                            .unwrap_or("")
                            .split_whitespace()
                            .map(String::from),
                    );
                }
                for c in children {
                    walk(c, out);
                }
            }
            _ => {}
        }
    }
    for p in presets {
        walk(&p.node(site, ""), &mut out);
    }
    out
}

/// Cadre d'un élément ; `own` : classes des outils, laissées de côté.
pub fn frame_of(n: &Node, own: &HashSet<String>) -> Frame {
    let user = |list: &str| {
        list.split_whitespace()
            .filter(|c| !own.contains(*c) && role_of(c).is_none())
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let keep = |a: &&Attr| !TOOL_ATTRS.contains(&a.name.as_str());
    match n {
        Node::Image(img) => {
            let mut attrs: Vec<Attr> = img.attrs.iter().filter(keep).cloned().collect();
            if let Some(name) = &img.name {
                attrs.push(Attr {
                    name: revel_model::LAYER_NAME_ATTR.into(),
                    value: Some(name.clone()),
                    when: None,
                });
            }
            if img.hidden {
                attrs.push(Attr {
                    name: revel_model::HIDDEN_ATTR.into(),
                    value: None,
                    when: None,
                });
            }
            Frame {
                classes: img
                    .class
                    .as_deref()
                    .and_then(literal)
                    .map(|c| user(&c))
                    .unwrap_or_default(),
                alt: img.alt.clone().filter(|a| !matches!(a.trim(), "" | "\"\"")),
                attrs,
                image: Some(img.clone()),
            }
        }
        Node::Element { tag, attrs, .. } => {
            let inner = first_image(n);
            let alt = if tag.eq_ignore_ascii_case("img") {
                attr_value(attrs, "alt").map(|a| crate::canvas::quote(&a))
            } else {
                inner
                    .and_then(|i| i.alt.clone())
                    .filter(|a| !matches!(a.trim(), "" | "\"\""))
            };
            Frame {
                classes: attr_value(attrs, "class")
                    .map(|c| user(&c))
                    .unwrap_or_default(),
                alt,
                attrs: attrs.iter().filter(keep).cloned().collect(),
                image: inner.cloned(),
            }
        }
        _ => Frame::default(),
    }
}

/// Cadre reporté sur la nouvelle forme de l'outil : classes ajoutées à celles de l'outil,
/// attributs posés, texte alternatif et réglages sur son image (racine ou image du dessous).
pub fn carry_frame(n: &mut Node, f: &Frame) {
    let join = |base: &str, extra: &[String]| {
        let mut l: Vec<String> = base.split_whitespace().map(String::from).collect();
        for c in extra {
            if !l.contains(c) {
                l.push(c.clone());
            }
        }
        l.join(" ")
    };
    let settings = |img: &mut ImageNode, f: &Frame| {
        if let Some(a) = &f.alt {
            img.alt = Some(a.clone());
        }
        if let Some(o) = &f.image {
            img.loading = img.loading.take().or_else(|| o.loading.clone());
            img.widths = img.widths.take().or_else(|| o.widths.clone());
            img.sizes = img.sizes.take().or_else(|| o.sizes.clone());
            img.ratio = img.ratio.take().or_else(|| o.ratio.clone());
            img.optional |= o.optional;
        }
    };
    match n {
        Node::Image(img) => {
            let base = img.class.as_deref().and_then(literal).unwrap_or_default();
            let c = join(&base, &f.classes);
            img.class = (!c.is_empty()).then(|| crate::canvas::quote(&c));
            settings(img, f);
            for a in &f.attrs {
                if a.name == revel_model::LAYER_NAME_ATTR {
                    img.name = a.value.clone();
                } else if a.name == revel_model::HIDDEN_ATTR {
                    img.hidden = true;
                } else if let Some(x) = img.attrs.iter_mut().find(|x| x.name == a.name) {
                    *x = a.clone();
                } else {
                    img.attrs.push(a.clone());
                }
            }
        }
        Node::Element { tag, attrs, .. } => {
            let base = attr_value(attrs, "class").unwrap_or_default();
            let c = join(&base, &f.classes);
            if !c.is_empty() {
                match attrs.iter_mut().find(|a| a.name == "class") {
                    Some(a) => a.value = Some(c),
                    None => attrs.insert(
                        0,
                        Attr {
                            name: "class".into(),
                            value: Some(c),
                            when: None,
                        },
                    ),
                }
            }
            for a in &f.attrs {
                if let Some(x) = attrs.iter_mut().find(|x| x.name == a.name) {
                    *x = a.clone();
                } else {
                    attrs.push(a.clone());
                }
            }
            if tag.eq_ignore_ascii_case("img") {
                if let Some(alt) = f.alt.as_deref().and_then(literal) {
                    match attrs.iter_mut().find(|a| a.name == "alt") {
                        Some(a) => a.value = Some(alt),
                        None => attrs.push(Attr {
                            name: "alt".into(),
                            value: Some(alt),
                            when: None,
                        }),
                    }
                }
            } else if let Some(img) = first_image_mut(n) {
                settings(img, f);
            }
        }
        _ => {}
    }
}

// ------------------------------------------------------------------ carrousel (D-174)

/// Fonction d'un carrousel : images seules, contenu libre par diapositive, mosaïque d'images.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarouselMode {
    Images,
    Content,
    Mosaic,
}

/// Attribut de la disposition en mosaïque, posé sur la racine du carrousel.
pub const CAROUSEL_LAYOUT: &str = "data-revel-layout";

fn has_attr(n: &Node, name: &str) -> bool {
    matches!(n, Node::Element { attrs, .. } if attrs.iter().any(|a| a.name == name))
}

/// Piste d'un carrousel (`data-revel-track`) : son identifiant et ses enfants.
pub fn carousel_track(root: &Node) -> Option<(&str, &[Node])> {
    let Node::Element { children, .. } = root else {
        return None;
    };
    // Piste enfant de la racine (carrousels de Revel) ou placée plus bas dans la construction
    // (diaporama d'un site importé : section › média › piste, D-247), hors d'un autre carrousel.
    children.iter().find_map(|c| match c {
        Node::Element {
            id: Some(id),
            children,
            ..
        } if has_attr(c, "data-revel-track") => Some((id.as_str(), children.as_slice())),
        Node::Element { .. } if !has_attr(c, "data-revel-slider") => carousel_track(c),
        _ => None,
    })
}

/// Champ du contenu qui fournit les images (piste faite d'une seule liste) : son expression.
pub fn carousel_field(root: &Node) -> Option<&str> {
    match carousel_track(root)?.1 {
        [Node::Each { expr, .. }] => Some(expr.as_str()),
        _ => None,
    }
}

/// Fonction en cours, lue dans la construction.
pub fn carousel_mode(root: &Node) -> CarouselMode {
    if matches!(root, Node::Element { attrs, .. } if attrs.iter().any(|a| a.name == CAROUSEL_LAYOUT && a.value.as_deref() == Some("mosaic")))
    {
        return CarouselMode::Mosaic;
    }
    let slides = carousel_track(root).map(|t| t.1).unwrap_or_default();
    let image = |n: &Node| match n {
        Node::Image(_) => true,
        Node::Each { children, .. } => matches!(children.as_slice(), [Node::Image(_)]),
        _ => false,
    };
    if slides.iter().all(image) {
        CarouselMode::Images
    } else {
        CarouselMode::Content
    }
}

/// Change la fonction : images sorties de leurs diapositives ou mises chacune dans une
/// diapositive ; mosaïque : disposition de la racine (les images restent).
pub fn carousel_set_mode(site: &Site, root_at: &Target, mode: CarouselMode) -> Option<Command> {
    let root = address::node(site, root_at).ok()?;
    let cur = carousel_mode(root);
    if cur == mode {
        return None;
    }
    let (track_id, slides) = carousel_track(root)?;
    let track = Parent {
        owner: root_at.owner.clone(),
        node: Some(track_id.to_string()),
        branch: Branch::Children,
    };
    let mut taken = site.node_ids();
    let mut commands = Vec::new();
    let to_images = mode != CarouselMode::Content && cur == CarouselMode::Content;
    let to_content = mode == CarouselMode::Content;
    for (index, n) in slides.iter().enumerate() {
        let node = if to_images {
            match n {
                Node::Each { .. } | Node::Image(_) => continue,
                _ => Node::Image(first_image(n).cloned().unwrap_or_else(|| {
                    let id = fresh(&taken);
                    taken.insert(id.clone());
                    revel_model::ImageNode {
                        id: Some(id),
                        src: "\"\"".into(),
                        alt: Some("\"\"".into()),
                        ..Default::default()
                    }
                })),
            }
        } else if to_content {
            match n {
                Node::Image(_) => {
                    let id = fresh(&taken);
                    taken.insert(id.clone());
                    Node::Element {
                        id: Some(id),
                        tag: "div".into(),
                        attrs: Vec::new(),
                        children: vec![n.clone()],
                    }
                }
                _ => continue,
            }
        } else {
            continue;
        };
        commands.push(Command::Replace {
            parent: track.clone(),
            index,
            node,
        });
    }
    match mode {
        CarouselMode::Mosaic => commands.push(Command::SetAttr {
            at: root_at.clone(),
            name: CAROUSEL_LAYOUT.into(),
            value: Some("mosaic".into()),
        }),
        _ if cur == CarouselMode::Mosaic => commands.push(Command::RemoveAttr {
            at: root_at.clone(),
            name: CAROUSEL_LAYOUT.into(),
        }),
        _ => {}
    }
    Some(Command::Batch { commands })
}

/// Images tirées d'un champ du contenu (`expr` : liste d'adresses d'images), ou de nouveau
/// choisies une à une (`None` : trois images vides).
pub fn carousel_set_field(site: &Site, root_at: &Target, expr: Option<&str>) -> Option<Command> {
    let root = address::node(site, root_at).ok()?;
    let (track_id, slides) = carousel_track(root)?;
    let track = Parent {
        owner: root_at.owner.clone(),
        node: Some(track_id.to_string()),
        branch: Branch::Children,
    };
    let mut taken = site.node_ids();
    let mut id = || {
        let i = fresh(&taken);
        taken.insert(i.clone());
        Some(i)
    };
    let mut commands: Vec<Command> = (0..slides.len())
        .rev()
        .map(|index| Command::RemoveAt {
            parent: track.clone(),
            index,
        })
        .collect();
    let image = |id: Option<String>, src: &str| {
        Node::Image(revel_model::ImageNode {
            id,
            src: src.into(),
            alt: Some("\"\"".into()),
            ..Default::default()
        })
    };
    match expr {
        Some(e) => commands.push(Command::Insert {
            parent: track,
            index: 0,
            node: Node::Each {
                id: id(),
                expr: e.to_string(),
                item: "image".into(),
                children: vec![image(id(), "image")],
                empty: Vec::new(),
            },
        }),
        None => {
            for index in 0..3 {
                commands.push(Command::Insert {
                    parent: track.clone(),
                    index,
                    node: image(id(), "\"\""),
                });
            }
        }
    }
    Some(Command::Batch { commands })
}

/// Propriétés texte d'un composant qui servent de repère par défaut (D-217) : celles dont la
/// valeur écrite diffère à chaque utilisation, sans les simples nombres (« 01 »).
pub fn default_label_props(site: &Site, component: &str) -> Vec<String> {
    let Some(c) = site.component(component) else {
        return Vec::new();
    };
    let mut uses: Vec<std::collections::BTreeMap<String, String>> = Vec::new();
    let mut look = |nodes: &[Node]| {
        revel_model::ids::walk(nodes, &mut |n| {
            if let Node::Use {
                component: k, args, ..
            } = n
                && k == component
            {
                uses.push(args.clone());
            }
        });
    };
    for p in &site.pages {
        look(&p.body);
    }
    for l in &site.layouts {
        look(&l.body);
    }
    for k in &site.components {
        look(&k.body);
    }
    c.props
        .iter()
        .filter(|p| matches!(p.kind, revel_model::PropKind::Text))
        .filter(|p| {
            let vals: Vec<String> = uses
                .iter()
                .filter_map(|a| a.get(&p.name).and_then(|v| crate::canvas::literal(v)))
                .map(|v| v.trim().to_string())
                .collect();
            // Sans lettre (« 6 », « 40+ », « 0.19 % ») : un chiffre ne dit pas de quelle
            // utilisation il s'agit.
            let numeric = vals.iter().all(|v| !v.chars().any(char::is_alphabetic));
            let distinct: std::collections::HashSet<&String> = vals.iter().collect();
            !vals.is_empty() && !numeric && (uses.len() < 2 || distinct.len() == vals.len())
        })
        // La première seulement : un repère court (« 3D tools », pas le nom, la description et
        // la liste mis bout à bout). « Label from » en choisit d'autres.
        .take(1)
        .map(|p| p.name.clone())
        .collect()
}

/// Repère d'une utilisation de composant dans les calques (D-217) : celui donné à la main, sinon
/// les valeurs écrites des propriétés choisies dans le composant (sinon celles qui diffèrent à
/// chaque utilisation), mises bout à bout.
pub fn use_label(site: &Site, n: &Node) -> Option<String> {
    let Node::Use {
        component,
        args,
        attrs,
        ..
    } = n
    else {
        return None;
    };
    if let Some(l) = attrs
        .iter()
        .find(|a| a.name == revel_model::LABEL_ATTR)
        .and_then(|a| a.value.as_deref())
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        return Some(l.to_string());
    }
    let c = site.component(component)?;
    let from = if c.label_from.is_empty() {
        default_label_props(site, component)
    } else {
        c.label_from.clone()
    };
    let parts: Vec<String> = from
        .iter()
        .filter_map(|p| {
            args.get(p)
                .and_then(|v| crate::canvas::literal(v))
                .or_else(|| {
                    c.props
                        .iter()
                        .find(|d| &d.name == p)
                        .and_then(|d| d.default.as_ref())
                        .and_then(|v| v.as_str().map(str::to_string))
                })
        })
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}
