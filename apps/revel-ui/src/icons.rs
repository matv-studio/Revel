//! Icônes (traits de 1,5 px, 16 px), dessinées pour Revel.

use leptos::prelude::*;

fn svg(path: &'static str) -> AnyView {
    view! {
        <svg class="icon" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"
            fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
            inner_html=path></svg>
    }
    .into_any()
}

/// Marque de Revel (logos clair et sombre fournis par l'utilisateur le 30/11/2026,
/// `apps/revel-app/logo/`, images produites par `tools/app-icons.py`) : celle du thème affiché.
pub fn logo() -> AnyView {
    view! {
        <span class="logo-mark" aria-hidden="true">
            <img class="logo-img logo-img--dark" src="/brand/revel-sombre.png" alt="" draggable="false"/>
            <img class="logo-img logo-img--light" src="/brand/revel-clair.png" alt="" draggable="false"/>
        </span>
    }
    .into_any()
}

pub fn grid() -> AnyView {
    svg(
        r#"<rect x="2.5" y="2.5" width="4.5" height="4.5" rx="1"/><rect x="9" y="2.5" width="4.5" height="4.5" rx="1"/><rect x="2.5" y="9" width="4.5" height="4.5" rx="1"/><rect x="9" y="9" width="4.5" height="4.5" rx="1"/>"#,
    )
}

pub fn upload() -> AnyView {
    svg(r#"<path d="M8 11V3M5 6l3-3 3 3M3 11v2h10v-2"/>"#)
}

pub fn settings() -> AnyView {
    svg(
        r#"<path d="M6.79 3.15 L6.97 1.48 L9.03 1.48 L9.21 3.15 L10.58 3.71 L11.88 2.66 L13.34 4.12 L12.29 5.42 L12.85 6.79 L14.52 6.97 L14.52 9.03 L12.85 9.21 L12.29 10.58 L13.34 11.88 L11.88 13.34 L10.58 12.29 L9.21 12.85 L9.03 14.52 L6.97 14.52 L6.79 12.85 L5.42 12.29 L4.12 13.34 L2.66 11.88 L3.71 10.58 L3.15 9.21 L1.48 9.03 L1.48 6.97 L3.15 6.79 L3.71 5.42 L2.66 4.12 L4.12 2.66 L5.42 3.71Z"/><circle cx="8" cy="8" r="2"/>"#,
    )
}

pub fn play() -> AnyView {
    svg(r#"<path d="M5 3.5v9l7-4.5z"/>"#)
}

pub fn close() -> AnyView {
    svg(r#"<path d="M4 4l8 8M12 4l-8 8"/>"#)
}

pub fn folder() -> AnyView {
    svg(
        r#"<path d="M2 4.5a1 1 0 0 1 1-1h3l1.5 1.5H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z"/>"#,
    )
}

pub fn import() -> AnyView {
    svg(r#"<path d="M8 2v8M5 7l3 3 3-3M3 12.5h10"/>"#)
}

pub fn moon() -> AnyView {
    svg(r#"<path d="M13 9.5A5.5 5.5 0 0 1 6.5 3a5.5 5.5 0 1 0 6.5 6.5z"/>"#)
}

pub fn plus() -> AnyView {
    svg(r#"<path d="M8 3v10M3 8h10"/>"#)
}

pub fn edit() -> AnyView {
    svg(r#"<path d="M10.5 3l2.5 2.5L6 12.5H3.5V10z"/>"#)
}

pub fn trash() -> AnyView {
    svg(r#"<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.5 8.5h6l.5-8.5"/>"#)
}

/// Archiver un contenu (boîte d'archives).
pub fn archive() -> AnyView {
    svg(
        r#"<rect x="1.75" y="2.5" width="12.5" height="3" rx=".75"/><path d="M2.75 5.5v7.25a.75.75 0 0 0 .75.75h9a.75.75 0 0 0 .75-.75V5.5M6.5 8.5h3"/>"#,
    )
}

/// Désarchiver un contenu (flèche qui sort de la boîte).
pub fn unarchive() -> AnyView {
    svg(
        r#"<rect x="1.75" y="2.5" width="12.5" height="3" rx=".75"/><path d="M2.75 5.5v7.25a.75.75 0 0 0 .75.75h9a.75.75 0 0 0 .75-.75V5.5M8 12V8M6.25 9.75L8 8l1.75 1.75"/>"#,
    )
}

pub fn check() -> AnyView {
    svg(r#"<path d="M3 8.5l3 3 7-7"/>"#)
}

/// Ouvrir dans le navigateur.
pub fn external() -> AnyView {
    svg(
        r#"<path d="M9 2.5h4.5V7M13.5 2.5 7.5 8.5M11.5 9.5v3a1 1 0 0 1-1 1h-7a1 1 0 0 1-1-1v-7a1 1 0 0 1 1-1h3"/>"#,
    )
}

pub fn copy() -> AnyView {
    svg(
        r#"<rect x="5.5" y="5.5" width="8" height="8" rx="1.5"/><path d="M10.5 5.5v-2a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2"/>"#,
    )
}

/// Compte relié (deux maillons).
pub fn link() -> AnyView {
    svg(
        r#"<path d="M6.5 9.5l3-3M7 4.5l1-1a2.8 2.8 0 0 1 4 4l-1 1M9 11.5l-1 1a2.8 2.8 0 0 1-4-4l1-1"/>"#,
    )
}

/// Ordinateur (point de rupture de base).
pub fn desktop() -> AnyView {
    svg(r#"<rect x="1.5" y="2.5" width="13" height="8.5" rx="1"/><path d="M5.5 13.5h5M8 11v2.5"/>"#)
}

/// Écrans côte à côte (ordinateur, tablette, téléphone).
/// Canevas libre : flèches vers les quatre coins.
pub fn expand() -> AnyView {
    svg(
        r#"<path d="M2.5 6V2.5H6M10 2.5h3.5V6M13.5 10v3.5H10M6 13.5H2.5V10M2.5 2.5l4 4M13.5 2.5l-4 4M13.5 13.5l-4-4M2.5 13.5l4-4"/>"#,
    )
}

pub fn screens() -> AnyView {
    svg(
        r#"<rect x="0.75" y="3.5" width="7.5" height="7" rx="1"/><rect x="9.5" y="4.5" width="3.5" height="6" rx="0.75"/><rect x="13.75" y="5.5" width="1.5" height="4" rx="0.5"/>"#,
    )
}

/// Tablette (point de rupture intermédiaire).
pub fn tablet() -> AnyView {
    svg(r#"<rect x="3" y="1.5" width="10" height="13" rx="1.5"/><path d="M7 12.5h2"/>"#)
}

/// Téléphone (petit point de rupture).
pub fn mobile() -> AnyView {
    svg(r#"<rect x="4.5" y="1.5" width="7" height="13" rx="1.5"/><path d="M7.25 12.5h1.5"/>"#)
}

pub fn undo() -> AnyView {
    svg(r#"<path d="M5.5 3.5 2.5 6.5l3 3"/><path d="M2.5 6.5h7a4 4 0 0 1 0 8H7"/>"#)
}

pub fn redo() -> AnyView {
    svg(r#"<path d="m10.5 3.5 3 3-3 3"/><path d="M13.5 6.5h-7a4 4 0 0 0 0 8H9"/>"#)
}

/// Modèle 3D (médias, panneau Ajouter).
pub fn cube() -> AnyView {
    svg(r#"<path d="M8 1.8 13.5 5v6L8 14.2 2.5 11V5z"/><path d="M2.5 5 8 8.2 13.5 5M8 8.2v6"/>"#)
}

/// Élément HTML (calques).
pub fn box_() -> AnyView {
    svg(r#"<rect x="2.5" y="2.5" width="11" height="11" rx="1.5"/>"#)
}

/// Texte (calques).
pub fn text() -> AnyView {
    svg(r#"<path d="M3 3.5h10M8 3.5v9"/>"#)
}

/// Titre (calques).
pub fn heading() -> AnyView {
    svg(r#"<path d="M3.5 3v10M10.5 3v10M3.5 8h7"/>"#)
}

/// Bouton (calques).
pub fn button() -> AnyView {
    svg(r#"<rect x="1.5" y="4.5" width="13" height="7" rx="3.5"/><path d="M5.5 8h5"/>"#)
}

/// Champ de formulaire (calques).
pub fn field() -> AnyView {
    svg(r#"<rect x="1.5" y="4.5" width="13" height="7" rx="1.5"/><path d="M4.5 6.5v3"/>"#)
}

/// Menu de navigation (calques).
pub fn menu() -> AnyView {
    svg(r#"<path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11"/>"#)
}

/// Section (calques).
pub fn section() -> AnyView {
    svg(r#"<path d="M1.5 3h13M1.5 13h13"/><rect x="3.5" y="5.5" width="9" height="5" rx="1"/>"#)
}

/// Expression `{{ … }}` (calques).
pub fn braces() -> AnyView {
    svg(
        r#"<path d="M5.5 2.5C4 2.5 4 3.5 4 5s-.5 3-1.5 3c1 0 1.5 1.5 1.5 3s0 2.5 1.5 2.5M10.5 2.5c1.5 0 1.5 1 1.5 2.5s.5 3 1.5 3c-1 0-1.5 1.5-1.5 3s0 2.5-1.5 2.5"/>"#,
    )
}

/// Condition (calques).
pub fn branch() -> AnyView {
    svg(
        r#"<circle cx="4.5" cy="3.5" r="1.5"/><circle cx="4.5" cy="12.5" r="1.5"/><circle cx="11.5" cy="5.5" r="1.5"/><path d="M4.5 5v6M11.5 7c0 2.5-2 3.5-5.5 4"/>"#,
    )
}

/// Boucle (calques).
pub fn repeat() -> AnyView {
    svg(
        r#"<path d="M3 7V6a2.5 2.5 0 0 1 2.5-2.5h7M10.5 1.5l2 2-2 2M13 9v1a2.5 2.5 0 0 1-2.5 2.5h-7M5.5 14.5l-2-2 2-2"/>"#,
    )
}

/// Composant (calques).
pub fn component() -> AnyView {
    svg(r#"<path d="M8 1.5 14.5 8 8 14.5 1.5 8z"/><path d="M8 5 11 8 8 11 5 8z"/>"#)
}

/// Recadrer une image (D-180).
pub fn crop() -> AnyView {
    svg(r#"<path d="M4.5 1.5V11a.5.5 0 0 0 .5.5h9.5"/><path d="M1.5 4.5H11a.5.5 0 0 1 .5.5v9.5"/>"#)
}

/// Image (calques).
pub fn image() -> AnyView {
    svg(
        r#"<rect x="2" y="3" width="12" height="10" rx="1.5"/><circle cx="6" cy="6.5" r="1.2"/><path d="m2.5 12 4-3.5 3 2.5 2-1.5 2 2"/>"#,
    )
}

/// Code (HTML brut, variable).
/// Dégradé linéaire.
pub fn gradient_linear() -> AnyView {
    svg(
        r#"<rect x="2.5" y="2.5" width="11" height="11" rx="1.5"/><path d="M5 2.5v11M8 2.5v11M11 2.5v11" stroke-opacity=".45"/>"#,
    )
}

/// Dégradé radial.
pub fn gradient_radial() -> AnyView {
    svg(
        r#"<rect x="2.5" y="2.5" width="11" height="11" rx="1.5"/><circle cx="8" cy="8" r="2"/><circle cx="8" cy="8" r="4" stroke-opacity=".45"/>"#,
    )
}

/// Étiquette (sélecteur de balise : toutes les balises d'un type).
pub fn tag() -> AnyView {
    svg(r#"<path d="M2.5 3.5v4l6 6 5-5-6-6h-4z"/><circle cx="5.5" cy="5.5" r="1"/>"#)
}

pub fn code() -> AnyView {
    svg(r#"<path d="M5.5 4.5 2 8l3.5 3.5M10.5 4.5 14 8l-3.5 3.5"/>"#)
}

/// Emplacement du contenu dans un gabarit.
pub fn slot() -> AnyView {
    svg(r#"<rect x="2.5" y="2.5" width="11" height="11" rx="1.5" stroke-dasharray="2 2"/>"#)
}

pub fn arrow_up() -> AnyView {
    svg(r#"<path d="M8 13V3M4 7l4-4 4 4"/>"#)
}

pub fn arrow_left() -> AnyView {
    svg(r#"<path d="M13 8H3M7 4L3 8l4 4"/>"#)
}

pub fn arrow_down() -> AnyView {
    svg(r#"<path d="M8 3v10M4 9l4 4 4-4"/>"#)
}

/// Envelopper dans un nouvel élément.
pub fn wrap() -> AnyView {
    svg(
        r#"<rect x="1.5" y="1.5" width="13" height="13" rx="2"/><rect x="5" y="5" width="6" height="6" rx="1"/>"#,
    )
}

pub fn chevron_down() -> AnyView {
    svg(r#"<path d="m4.5 6.5 3.5 3.5 3.5-3.5"/>"#)
}

pub fn chevron_left() -> AnyView {
    svg(r#"<path d="m9.5 4.5-3.5 3.5 3.5 3.5"/>"#)
}

pub fn chevron_right() -> AnyView {
    svg(r#"<path d="m6.5 4.5 3.5 3.5-3.5 3.5"/>"#)
}

pub fn arrow_right() -> AnyView {
    svg(r#"<path d="M3 8h10M9 4l4 4-4 4"/>"#)
}

/// Inverser l'ordre.
pub fn reverse() -> AnyView {
    svg(r#"<path d="M4.5 2.5 2 5l2.5 2.5M2 5h9.5M11.5 8.5 14 11l-2.5 2.5M14 11H4.5"/>"#)
}

/// Pipette.
pub fn eyedropper() -> AnyView {
    svg(
        r#"<path d="M10.5 2.5a1.8 1.8 0 0 1 2.5 0l.5.5a1.8 1.8 0 0 1 0 2.5L12 7l-3-3z"/><path d="M9 4 3.5 9.5 3 12l-1 1.5.5.5L4 13l2.5-.5L12 7"/>"#,
    )
}

pub fn text_left() -> AnyView {
    svg(r#"<path d="M2.5 4h11M2.5 8h7M2.5 12h9"/>"#)
}

pub fn text_center() -> AnyView {
    svg(r#"<path d="M2.5 4h11M4.5 8h7M3.5 12h9"/>"#)
}

pub fn text_right() -> AnyView {
    svg(r#"<path d="M2.5 4h11M6.5 8h7M4.5 12h9"/>"#)
}

pub fn text_justify() -> AnyView {
    svg(r#"<path d="M2.5 4h11M2.5 8h11M2.5 12h11"/>"#)
}

pub fn italic() -> AnyView {
    svg(r#"<path d="M6.5 3h6M3.5 13h6M9.5 3l-3 10"/>"#)
}

pub fn underline() -> AnyView {
    svg(r#"<path d="M4.5 2.5v5a3.5 3.5 0 0 0 7 0v-5M3.5 13.5h9"/>"#)
}

pub fn strike() -> AnyView {
    svg(
        r#"<path d="M2.5 8h11M11 4.5C10.5 3.3 9.4 2.5 8 2.5 6 2.5 4.8 3.6 4.8 5c0 1 .6 1.7 1.7 2.2M5 11.3c.5 1.3 1.6 2.2 3.1 2.2 2 0 3.3-1.1 3.3-2.6 0-.6-.2-1.1-.5-1.5"/>"#,
    )
}

/// Angles indépendants.
pub fn corners() -> AnyView {
    svg(
        r#"<path d="M2.5 6V4.5a2 2 0 0 1 2-2H6M10 2.5h1.5a2 2 0 0 1 2 2V6M13.5 10v1.5a2 2 0 0 1-2 2H10M6 13.5H4.5a2 2 0 0 1-2-2V10"/>"#,
    )
}

/// Bordure : tous les côtés.
pub fn side_all() -> AnyView {
    svg(r#"<rect x="2.5" y="2.5" width="11" height="11" rx="1"/>"#)
}

fn side(active: &'static str) -> AnyView {
    view! {
        <svg class="icon" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"
            fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <rect x="2.5" y="2.5" width="11" height="11" rx="1" stroke-dasharray="1.5 2" opacity=".55"/>
            <path d=active/>
        </svg>
    }
    .into_any()
}

pub fn side_top() -> AnyView {
    side("M2.5 2.5h11")
}

pub fn side_right() -> AnyView {
    side("M13.5 2.5v11")
}

pub fn side_bottom() -> AnyView {
    side("M2.5 13.5h11")
}

pub fn side_left() -> AnyView {
    side("M2.5 2.5v11")
}

/// Réinitialiser (flèche qui revient en arrière).
pub fn reset() -> AnyView {
    svg(r#"<path d="M3 8a5 5 0 1 0 1.5-3.6"/><path d="M3.5 2.5v2.5H6"/>"#)
}

/// Une page.
pub fn page() -> AnyView {
    svg(
        r#"<path d="M4.5 2h4.5l2.5 2.5V13a.5.5 0 0 1-.5.5h-6.5A.5.5 0 0 1 4 13V2.5A.5.5 0 0 1 4.5 2z"/>"#,
    )
}

/// Collections du CMS.
pub fn database() -> AnyView {
    svg(
        r#"<ellipse cx="8" cy="3.8" rx="5" ry="1.8"/><path d="M3 3.8v8.4c0 1 2.2 1.8 5 1.8s5-.8 5-1.8V3.8M3 8c0 1 2.2 1.8 5 1.8s5-.8 5-1.8"/>"#,
    )
}

/// Interactions (éclair).
pub fn bolt() -> AnyView {
    svg(r#"<path d="M9 1.5 3.5 9H8l-1 5.5L12.5 7H8z"/>"#)
}

/// Éclair barré : média publié tel quel, sans optimisation (D-226).
pub fn bolt_off() -> AnyView {
    svg(
        r#"<path d="M9 1.5 6.6 4.8M5.1 6.9 3.5 9H8l-1 5.5 2.4-3.3M10.9 9.1 12.5 7H8l1-5.5"/><path d="m2.5 2.5 11 11"/>"#,
    )
}

/// Pointeur de la souris (déclencheur « au clic »).
pub fn pointer() -> AnyView {
    svg(r#"<path d="M4 2.5v10l2.8-2.6 1.9 4.1 1.8-.8-1.9-4.1H12.5z"/>"#)
}

/// Plus d'actions.
pub fn more() -> AnyView {
    view! {
        <svg class="icon" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" fill="currentColor">
            <circle cx="3.5" cy="8" r="1.2"/><circle cx="8" cy="8" r="1.2"/><circle cx="12.5" cy="8" r="1.2"/>
        </svg>
    }
    .into_any()
}

/// Modèle de pages (gabarit, modèle d'une collection) : pages empilées faites d'une même mise en page.
pub fn template() -> AnyView {
    svg(
        r#"<rect x="4.5" y="1.5" width="10" height="10.5" rx="1.5"/><path d="M2 4.5v8.5a1.5 1.5 0 0 0 1.5 1.5h8"/><path d="M4.5 4.5h10M8 4.5V12"/>"#,
    )
}

/// Design propre (page qui ne suit plus le modèle) : page et crayon.
pub fn own_design() -> AnyView {
    svg(
        r#"<path d="M8.5 14.5h-4A1.5 1.5 0 0 1 3 13V3a1.5 1.5 0 0 1 1.5-1.5h7A1.5 1.5 0 0 1 13 3v3"/><path d="M5.5 5h5M5.5 8h3"/><path d="M12.2 8.3l2 2-4.2 4.2-2.5.5.5-2.5z"/>"#,
    )
}

/// Épingle (champ montré en colonne).
pub fn pin() -> AnyView {
    svg(r#"<path d="M6 1.5h4l-.6 4.2 2.6 2.3v1.5H4V8l2.6-2.3z"/><path d="M8 9.5v5"/>"#)
}

/// Épingle pleine (champ montré en colonne).
pub fn pin_filled() -> AnyView {
    view! {
        <svg class="icon" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round">
            <path d="M6 1.5h4l-.6 4.2 2.6 2.3v1.5H4V8l2.6-2.3z"/><path d="M8 9.5v5" fill="none"/>
        </svg>
    }
    .into_any()
}

/// Disposition des panneaux.
pub fn layout() -> AnyView {
    svg(
        r#"<rect x="1.5" y="2.5" width="13" height="11" rx="1.5"/><path d="M5.5 2.5v11M10.5 2.5v11"/>"#,
    )
}

/// Onglets : rangée d'onglets au-dessus d'un panneau.
pub fn tabs() -> AnyView {
    svg(
        r#"<rect x="1.5" y="2.5" width="13" height="11" rx="1.5"/><path d="M6 2.5V6h8.5M10.25 2.5V6"/>"#,
    )
}

/// Recherche.
pub fn search() -> AnyView {
    svg(r#"<circle cx="7" cy="7" r="4.5"/><path d="m10.5 10.5 3 3"/>"#)
}

/// Affichage du canevas (règles, guides).
pub fn ruler() -> AnyView {
    svg(
        r#"<rect x="1.75" y="5.25" width="12.5" height="5.5" rx="1"/><path d="M4.5 5.25v2.25M7 5.25v1.5M9.5 5.25v2.25M12 5.25v1.5"/>"#,
    )
}

/// Champ date.
pub fn calendar() -> AnyView {
    svg(
        r#"<rect x="2.75" y="3.75" width="10.5" height="9.5" rx="1.5"/><path d="M2.75 6.75h10.5M5.5 2.5v2.5M10.5 2.5v2.5"/>"#,
    )
}

/// Champ oui / non.
pub fn toggle() -> AnyView {
    svg(
        r#"<rect x="1.75" y="4.75" width="12.5" height="6.5" rx="3.25"/><circle cx="11" cy="8" r="1.75"/>"#,
    )
}

/// Champ nombre.
pub fn hash() -> AnyView {
    svg(r#"<path d="M6.25 2.75 5 13.25M11 2.75 9.75 13.25M3 6h10.5M2.5 10H13"/>"#)
}

/// Poignée de déplacement.
pub fn grip() -> AnyView {
    svg(
        r#"<g fill="currentColor" stroke="none"><circle cx="6" cy="4" r="1.1"/><circle cx="10" cy="4" r="1.1"/><circle cx="6" cy="8" r="1.1"/><circle cx="10" cy="8" r="1.1"/><circle cx="6" cy="12" r="1.1"/><circle cx="10" cy="12" r="1.1"/></g>"#,
    )
}

/// Caché (œil barré).
pub fn eye_off() -> AnyView {
    svg(
        r#"<path d="M2 8s2.25-4.25 6-4.25S14 8 14 8s-2.25 4.25-6 4.25S2 8 2 8z"/><circle cx="8" cy="8" r="1.75"/><path d="M3 13 13 3"/>"#,
    )
}

/// Avertissement.
pub fn warning() -> AnyView {
    svg(
        r#"<path d="M8 2.5 14 13H2L8 2.5z"/><path d="M8 6.75v3"/><circle cx="8" cy="11.4" r=".4" fill="currentColor"/>"#,
    )
}

/// Aide d'un champ (texte au survol).
pub fn info() -> AnyView {
    svg(
        r#"<circle cx="8" cy="8" r="5.75"/><path d="M8 7.25v3.5"/><circle cx="8" cy="5.1" r=".4" fill="currentColor"/>"#,
    )
}

/// Sélectionner l'élément parent.
pub fn parent() -> AnyView {
    // Flèche en coude vers le haut et la gauche : remonter d'un niveau (différente de « Monter »).
    svg(r#"<path d="M13 12.5H8.5a3.5 3.5 0 0 1-3.5-3.5V3"/><path d="M2.5 5.5 5 3l2.5 2.5"/>"#)
}

/// Tout replier.
pub fn collapse() -> AnyView {
    svg(r#"<path d="m4.5 6 3.5-3 3.5 3M4.5 10l3.5 3 3.5-3"/>"#)
}

/// Tout déplier (après un repli des calques) : flèches qui s'écartent d'un trait.
pub fn unfold() -> AnyView {
    svg(r#"<path d="M8 3v10M5 5.5 8 2.5l3 3M5 10.5l3 3 3-3"/>"#)
}

/// Structure seulement (calques) : cadre partagé en blocs.
pub fn structure() -> AnyView {
    svg(
        r#"<rect x="2.5" y="2.5" width="11" height="11" rx="1.5"/><path d="M2.5 6.5h11M6.5 6.5v7"/>"#,
    )
}

/// Vue en liste.
pub fn list() -> AnyView {
    svg(r#"<path d="M5.5 4h8M5.5 8h8M5.5 12h8M2.5 4h.01M2.5 8h.01M2.5 12h.01"/>"#)
}

/// Globe (langues).
pub fn globe() -> AnyView {
    svg(
        r#"<circle cx="8" cy="8" r="6"/><path d="M2 8h12M8 2c1.8 1.7 2.6 3.7 2.6 6S9.8 12.3 8 14M8 2C6.2 3.7 5.4 5.7 5.4 8s.8 4.3 2.6 6"/>"#,
    )
}

/// Gras.
pub fn bold() -> AnyView {
    svg(r#"<path d="M5 3h4a2.5 2.5 0 0 1 0 5H5zM5 8h4.8a2.5 2.5 0 0 1 0 5H5z"/>"#)
}

/// Liste numérotée.
pub fn list_ordered() -> AnyView {
    svg(
        r#"<path d="M7 4h7M7 8h7M7 12h7"/><path d="M2.5 3.2 3.5 2.7V6M2.3 9.6c.3-.6 1.9-.7 1.9.3 0 .7-1.9 1.6-1.9 2.6h2" stroke-width="1.2"/>"#,
    )
}

/// Vidéo (pellicule).
pub fn video() -> AnyView {
    svg(r#"<rect x="2" y="3.5" width="9" height="9" rx="1.5"/><path d="m11 7 3-2v6l-3-2"/>"#)
}

/// Son (note).
pub fn audio() -> AnyView {
    svg(
        r#"<path d="M6 12V4l7-1.5v8"/><circle cx="4.5" cy="12" r="1.5"/><circle cx="11.5" cy="10.5" r="1.5"/>"#,
    )
}

/// Document (feuille cornée).
pub fn file() -> AnyView {
    svg(r#"<path d="M4 2h5l3 3v9H4z"/><path d="M9 2v3h3M6 8.5h4M6 11h4"/>"#)
}

/// Police de caractères.
pub fn font() -> AnyView {
    svg(r#"<path d="M3 13 6.5 3h1L11 13M4.3 9.5h5.4M11.5 13h2.5"/>"#)
}

/// Nouveau dossier.
pub fn folder_plus() -> AnyView {
    svg(
        r#"<path d="M2 4.5a1 1 0 0 1 1-1h3l1.5 1.5H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z"/><path d="M8 7v4M6 9h4"/>"#,
    )
}

/// Tri (flèches haut et bas).
pub fn sort() -> AnyView {
    svg(r#"<path d="M5 3v10M2.5 10.5 5 13l2.5-2.5M11 13V3M8.5 5.5 11 3l2.5 2.5"/>"#)
}

/// Filtre (entonnoir).
pub fn filter() -> AnyView {
    svg(r#"<path d="M2.5 3.5h11L9.5 8.5v4l-3 1.5V8.5z"/>"#)
}

/// Retour (chevron vers la gauche).
pub fn back() -> AnyView {
    svg(r#"<path d="M10 3.5 5.5 8l4.5 4.5"/>"#)
}

/// Brouillon (crayon barré d'un trait).
pub fn draft() -> AnyView {
    svg(r#"<path d="M3 13h3l7-7-3-3-7 7z"/><path d="M8.5 4.5l3 3"/>"#)
}

/// Visible (propriété de visibilité).
pub fn eye() -> AnyView {
    svg(
        r#"<path d="M2 8s2.25-4.25 6-4.25S14 8 14 8s-2.25 4.25-6 4.25S2 8 2 8z"/><circle cx="8" cy="8" r="1.75"/>"#,
    )
}

/// Détacher (une utilisation de composant).
pub fn unlink() -> AnyView {
    svg(
        r#"<path d="M7 4.5l1-1a2.8 2.8 0 0 1 4 4l-1 1M9 11.5l-1 1a2.8 2.8 0 0 1-4-4l1-1M2.5 2.5l2 2M13.5 13.5l-2-2"/>"#,
    )
}

/// Relier à une propriété de composant (point, comme Webflow).
pub fn prop_dot() -> AnyView {
    svg(r#"<circle cx="8" cy="8" r="5.25"/><circle cx="8" cy="8" r="1.75" fill="currentColor"/>"#)
}

/// Traduction automatique (D-36) : étincelle.
pub fn sparkle() -> AnyView {
    svg(
        r#"<path d="M7 2.5l1.2 3.3L11.5 7 8.2 8.2 7 11.5 5.8 8.2 2.5 7l3.3-1.2z"/><path d="M12.5 10.5v3M11 12h3"/>"#,
    )
}

/// Télécharger.
pub fn download() -> AnyView {
    svg(r#"<path d="M8 3v8M5 8l3 3 3-3M3 11v2h10v-2"/>"#)
}

// ------------------------------------------------------------------------------------------------
// Disposition (styles, comme Webflow)

/// Retour à la ligne des éléments d'un flex.
pub fn wrap_lines() -> AnyView {
    svg(r#"<path d="M2 4.5h9a2.5 2.5 0 0 1 0 5H6.5"/><path d="m8 7.5-2 2 2 2M2 12h2.5"/>"#)
}

pub fn chevron_up() -> AnyView {
    svg(r#"<path d="m4.5 9.5 3.5-3.5 3.5 3.5"/>"#)
}

/// Réglage détaillé (clé).
pub fn wrench() -> AnyView {
    svg(
        r#"<path d="M10.2 2.3a3.2 3.2 0 0 0-3.6 4.3L2.5 10.7a1.4 1.4 0 0 0 2 2l4.1-4.1a3.2 3.2 0 0 0 4.3-3.6l-1.9 1.9-1.6-.4-.4-1.6Z"/>"#,
    )
}

/// Affichage « bloc en ligne ».
pub fn display_inline_block() -> AnyView {
    svg(r#"<rect x="4.5" y="4.5" width="7" height="7" rx="1"/><path d="M1.5 8h1.5M13 8h1.5"/>"#)
}

/// Affichage « flex en ligne ».
pub fn display_inline_flex() -> AnyView {
    svg(
        r#"<rect x="2.5" y="4.5" width="5" height="7" rx="1"/><rect x="8.5" y="4.5" width="5" height="7" rx="1"/>"#,
    )
}

/// Affichage « grille en ligne ».
pub fn display_inline_grid() -> AnyView {
    svg(
        r#"<rect x="3.5" y="3.5" width="4" height="4" rx=".8"/><rect x="8.5" y="3.5" width="4" height="4" rx=".8"/><rect x="3.5" y="8.5" width="4" height="4" rx=".8"/><rect x="8.5" y="8.5" width="4" height="4" rx=".8"/>"#,
    )
}

/// Affichage « en ligne » (texte).
pub fn display_inline() -> AnyView {
    svg(r#"<path d="M3 11.5 5.5 4.5 8 11.5M3.8 9.3h3.4M10.5 7v4.5M10.5 8.8c0-1.9 3-1.9 3 0v2.7"/>"#)
}

/// Affichage « contenu seul » (boîte en pointillés).
pub fn display_contents() -> AnyView {
    svg(r#"<rect x="2.5" y="2.5" width="11" height="11" rx="1.5" stroke-dasharray="2 2"/>"#)
}

pub fn align_left() -> AnyView {
    svg(r#"<path d="M2.5 2.5v11"/><rect x="4.5" y="5.5" width="7" height="5" rx="1"/>"#)
}

pub fn align_center_h() -> AnyView {
    svg(r#"<path d="M8 2.5v3M8 10.5v3"/><rect x="4" y="5.5" width="8" height="5" rx="1"/>"#)
}

pub fn align_right() -> AnyView {
    svg(r#"<path d="M13.5 2.5v11"/><rect x="4.5" y="5.5" width="7" height="5" rx="1"/>"#)
}

pub fn align_stretch_h() -> AnyView {
    svg(r#"<path d="M2.5 2.5v11M13.5 2.5v11"/><rect x="4.5" y="5.5" width="7" height="5" rx="1"/>"#)
}

pub fn align_top() -> AnyView {
    svg(r#"<path d="M2.5 2.5h11"/><rect x="5.5" y="4.5" width="5" height="7" rx="1"/>"#)
}

pub fn align_middle() -> AnyView {
    svg(r#"<path d="M2.5 8h3M10.5 8h3"/><rect x="5.5" y="4" width="5" height="8" rx="1"/>"#)
}

pub fn align_bottom() -> AnyView {
    svg(r#"<path d="M2.5 13.5h11"/><rect x="5.5" y="4.5" width="5" height="7" rx="1"/>"#)
}

pub fn align_stretch_v() -> AnyView {
    svg(r#"<path d="M2.5 2.5h11M2.5 13.5h11"/><rect x="5.5" y="4.5" width="5" height="7" rx="1"/>"#)
}

pub fn align_baseline() -> AnyView {
    svg(r#"<path d="M2.5 11.5h11M5 11.5V6M8 11.5v-7M11 11.5V8"/>"#)
}

pub fn space_between_h() -> AnyView {
    svg(
        r#"<path d="M2.5 2.5v11M13.5 2.5v11"/><rect x="4.2" y="5.5" width="2.6" height="5" rx=".6"/><rect x="9.2" y="5.5" width="2.6" height="5" rx=".6"/>"#,
    )
}

pub fn space_around_h() -> AnyView {
    svg(
        r#"<path d="M2.5 2.5v11M13.5 2.5v11"/><rect x="5" y="5.5" width="2" height="5" rx=".6"/><rect x="9" y="5.5" width="2" height="5" rx=".6"/>"#,
    )
}

pub fn space_between_v() -> AnyView {
    svg(
        r#"<path d="M2.5 2.5h11M2.5 13.5h11"/><rect x="5.5" y="4.2" width="5" height="2.6" rx=".6"/><rect x="5.5" y="9.2" width="5" height="2.6" rx=".6"/>"#,
    )
}

pub fn space_around_v() -> AnyView {
    svg(
        r#"<path d="M2.5 2.5h11M2.5 13.5h11"/><rect x="5.5" y="5" width="5" height="2" rx=".6"/><rect x="5.5" y="9" width="5" height="2" rx=".6"/>"#,
    )
}

/// Ordre : en premier.
pub fn order_first() -> AnyView {
    svg(r#"<path d="M3 3v10M13 8H6.5M9.5 5l-3 3 3 3"/>"#)
}

/// Ordre : en dernier.
pub fn order_last() -> AnyView {
    svg(r#"<path d="M13 3v10M3 8h6.5M6.5 5l3 3-3 3"/>"#)
}

/// Défilement continu : trois éléments sur une ligne, flèche de sens.
pub fn ticker() -> AnyView {
    svg(
        r#"<rect x="1.5" y="5" width="3.5" height="4" rx="1"/><rect x="6.25" y="5" width="3.5" height="4" rx="1"/><rect x="11" y="5" width="3.5" height="4" rx="1"/><path d="M4 12h8M10 10.5L12 12l-2 1.5"/>"#,
    )
}

/// Maçonnerie : colonnes de blocs de hauteurs différentes.
pub fn masonry() -> AnyView {
    svg(
        r#"<rect x="2" y="2" width="5" height="7" rx="1"/><rect x="9" y="2" width="5" height="4" rx="1"/><rect x="2" y="11" width="5" height="3" rx="1"/><rect x="9" y="8" width="5" height="6" rx="1"/>"#,
    )
}

/// Colonnes à tour de rôle : deux colonnes numérotées 1 et 2.
pub fn columns() -> AnyView {
    svg(
        r#"<rect x="2" y="2" width="5" height="12" rx="1"/><rect x="9" y="2" width="5" height="12" rx="1"/><path d="M4.5 5v2.5M10.5 5h1.5v1.25h-1.5v1.25h1.5"/>"#,
    )
}

/// Barre de progression : piste et partie remplie.
pub fn progress() -> AnyView {
    svg(
        r#"<rect x="1.5" y="6" width="13" height="4" rx="2"/><path d="M3.5 8h5" stroke-width="2.5"/>"#,
    )
}

/// Horloge : cadran et aiguilles.
/// Défilement de côté (D-217) : piste qui glisse dans un cadre.
pub fn hscroll() -> AnyView {
    svg(
        r#"<rect x="1.5" y="3.5" width="13" height="9" rx="1.5"/><rect x="4" y="6" width="3" height="4" rx=".5"/><rect x="8.5" y="6" width="3" height="4" rx=".5"/><path d="M12.5 14.5h-9"/>"#,
    )
}

/// Zone de glisser (D-217) : cadre pointillé, flèches dans les quatre sens.
/// Précédent / suivant (D-218) : une fiche entre deux chevrons.
pub fn prevnext() -> AnyView {
    svg(
        r#"<rect x="5" y="3" width="6" height="10" rx="1"/><path d="M3 6 1.5 8 3 10M13 6l1.5 2-1.5 2"/>"#,
    )
}

pub fn dragzone() -> AnyView {
    svg(
        r#"<rect x="1.5" y="1.5" width="13" height="13" rx="1.5" stroke-dasharray="2 2"/><path d="M8 4.5v7M4.5 8h7M8 4.5 6.8 5.7M8 4.5l1.2 1.2M8 11.5l-1.2-1.2M8 11.5l1.2-1.2M4.5 8l1.2-1.2M4.5 8l1.2 1.2M11.5 8l-1.2-1.2M11.5 8l-1.2 1.2"/>"#,
    )
}

pub fn clock() -> AnyView {
    svg(r#"<circle cx="8" cy="8" r="6"/><path d="M8 4.5V8l2.5 1.5"/>"#)
}

/// Toile de pixels : trait fait de carrés.
pub fn pixels() -> AnyView {
    svg(
        r#"<rect x="2" y="10" width="3" height="3"/><rect x="5" y="7" width="3" height="3"/><rect x="8" y="7" width="3" height="3"/><rect x="11" y="4" width="3" height="3"/>"#,
    )
}

/// Carrousel : diapositive entière et voisines coupées.
pub fn carousel() -> AnyView {
    svg(
        r#"<rect x="4" y="3" width="8" height="8" rx="1"/><path d="M1.5 4v6M14.5 4v6M6.5 13.5h3"/>"#,
    )
}

/// Accordéon : flèche vers le bas et trait de la ligne.
pub fn accordion() -> AnyView {
    svg(r#"<path d="M2.5 5.5h6M2.5 10.5h6M10.5 6.5 12.5 8.5l2-2"/>"#)
}

/// Barre de navigation : barre et menu.
pub fn navbar() -> AnyView {
    svg(
        r#"<rect x="1.5" y="3" width="13" height="4" rx="1"/><path d="M3.5 5h2.5M10 5h.01M12 5h.01M3 10h10M3 12.5h7"/>"#,
    )
}

/// Personne (profil).
pub fn user() -> AnyView {
    svg(
        r#"<circle cx="8" cy="5.5" r="2.75"/><path d="M2.75 13.75c.6-2.6 2.7-4.1 5.25-4.1s4.65 1.5 5.25 4.1"/>"#,
    )
}

/// Appareil photo (changer la photo du profil).
pub fn camera() -> AnyView {
    svg(
        r#"<path d="M2.25 5.25h2.5l1.1-1.75h4.3l1.1 1.75h2.5v7.5H2.25z"/><circle cx="8" cy="8.75" r="2.25"/>"#,
    )
}

/// Partage (réseaux sociaux : trois points reliés).
pub fn share() -> AnyView {
    svg(
        r#"<circle cx="12" cy="3.75" r="1.75"/><circle cx="4" cy="8" r="1.75"/><circle cx="12" cy="12.25" r="1.75"/><path d="m5.6 7.15 4.8-2.55M5.6 8.85l4.8 2.55"/>"#,
    )
}

/// Flux RSS (point et deux arcs).
pub fn rss() -> AnyView {
    svg(
        r#"<circle cx="3.75" cy="12.25" r="1" fill="currentColor" stroke="none"/><path d="M3 7.5A5.5 5.5 0 0 1 8.5 13"/><path d="M3 3a10 10 0 0 1 10 10"/>"#,
    )
}

/// Synchronisation (deux flèches en cercle).
pub fn sync() -> AnyView {
    svg(
        r#"<path d="M13 6.5A5.2 5.2 0 0 0 3.6 5"/><path d="M3.25 2.5v2.75H6"/><path d="M3 9.5A5.2 5.2 0 0 0 12.4 11"/><path d="M12.75 13.5v-2.75H10"/>"#,
    )
}

/// Palette de peintre (couleur d'une vignette).
pub fn palette() -> AnyView {
    svg(
        r#"<path d="M8 2.5a5.5 5.5 0 0 0 0 11c.9 0 1.3-.6 1.1-1.3-.3-.9.3-1.7 1.2-1.7h1.4a2 2 0 0 0 2-2A5.8 5.8 0 0 0 8 2.5Z"/><circle cx="5.2" cy="7.2" r=".7"/><circle cx="7.3" cy="5" r=".7"/><circle cx="10.2" cy="5.6" r=".7"/>"#,
    )
}

/// Nuage (site en ligne pas encore sur cet ordinateur).
pub fn cloud() -> AnyView {
    svg(
        r#"<path d="M4.5 12.5h7.25a2.75 2.75 0 0 0 .4-5.47 4 4 0 0 0-7.7-.86A3.2 3.2 0 0 0 4.5 12.5Z"/>"#,
    )
}

/// Nuage coché (modèles de Revel à jour).
pub fn cloud_check() -> AnyView {
    svg(
        r#"<path d="M4.5 12.5h7.25a2.75 2.75 0 0 0 .4-5.47 4 4 0 0 0-7.7-.86A3.2 3.2 0 0 0 4.5 12.5Z"/><path d="m6.3 9.2 1.3 1.3 2.3-2.5"/>"#,
    )
}

/// Nuage barré (hors connexion).
pub fn cloud_off() -> AnyView {
    svg(
        r#"<path d="M4.5 12.5h7.25a2.75 2.75 0 0 0 .4-5.47 4 4 0 0 0-7.7-.86A3.2 3.2 0 0 0 4.5 12.5Z"/><path d="m2.5 2.5 11 11"/>"#,
    )
}

/// Nuage avec flèche vers le bas (télécharger un site).
pub fn cloud_down() -> AnyView {
    svg(
        r#"<path d="M5 12.25H4.5a3.2 3.2 0 0 1-.05-6.33 4 4 0 0 1 7.7.86 2.75 2.75 0 0 1-.4 5.47H11"/><path d="M8 8.25v5.5M6 11.75l2 2 2-2"/>"#,
    )
}

/// Panier (boutique, D-129).
pub fn cart() -> AnyView {
    svg(
        r#"<path d="M2.5 3h1.6l1.5 7.2a1 1 0 0 0 1 .8h5.6a1 1 0 0 0 1-.75L14 6H5"/><circle cx="7" cy="13.25" r=".9"/><circle cx="12" cy="13.25" r=".9"/>"#,
    )
}

/// Pastille de panier : panier et point du nombre d'articles.
pub fn cart_badge() -> AnyView {
    svg(
        r#"<path d="M1.5 4h1.4l1.3 6.2a1 1 0 0 0 1 .8h4.9a1 1 0 0 0 1-.75L12 7.5H3.6"/><circle cx="5.8" cy="13.25" r=".9"/><circle cx="10" cy="13.25" r=".9"/><circle cx="12.5" cy="3.5" r="2" fill="currentColor" stroke="none"/>"#,
    )
}

/// Explication en info-bulle (ⓘ) : aucune phrase d'explication visible dans l'interface (D-169).
pub fn info_tip(text: String) -> impl IntoView {
    view! { <span class="settings-sub-info info-tip" title=text.clone() aria-label=text role="img">{info()}</span> }
}

/// État vide ou note : mot court visible, explication en info-bulle.
pub fn empty_tip(short: String, text: String) -> impl IntoView {
    view! { <p class="muted small empty-tip"><span>{short}</span>{info_tip(text)}</p> }
}

/// Note sans libellé : l'icône seule, sur sa ligne.
pub fn note_tip(text: String) -> impl IntoView {
    view! { <p class="muted small empty-tip">{info_tip(text)}</p> }
}

/// Place d'une icône absente (ligne d'un menu à coches non cochée).
pub fn blank() -> AnyView {
    view! { <svg class="icon" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"></svg> }
        .into_any()
}

/// Coller.
pub fn paste() -> AnyView {
    svg(r#"<rect x="3.5" y="2.75" width="9" height="11.5" rx="1.25"/><path d="M6 2.75V1.75h4v1"/>"#)
}

/// Vignettes plus grandes.
pub fn zoom_in() -> AnyView {
    svg(r#"<circle cx="7" cy="7" r="4.25"/><path d="m10.25 10.25 3.5 3.5M7 5v4M5 7h4"/>"#)
}

/// Vignettes plus petites.
pub fn zoom_out() -> AnyView {
    svg(r#"<circle cx="7" cy="7" r="4.25"/><path d="m10.25 10.25 3.5 3.5M5 7h4"/>"#)
}

/// Plan du site.
pub fn sitemap() -> AnyView {
    svg(
        r#"<rect x="1.75" y="2.5" width="4" height="3" rx=".75"/><rect x="10.25" y="2.5" width="4" height="3" rx=".75"/><rect x="6" y="10.5" width="4" height="3" rx=".75"/><path d="M3.75 5.5v2.5h8.5V5.5M8 8v2.5"/>"#,
    )
}

// Lecteur des vidéos et des sons (Médias, D-222).

/// Lecture : triangle plein (bouton posé sur une image).
pub fn play_solid() -> AnyView {
    svg(r#"<path d="M5 3.5v9l7.5-4.5z" fill="currentColor"/>"#)
}

pub fn pause() -> AnyView {
    svg(r#"<path d="M5.5 3.5v9M10.5 3.5v9"/>"#)
}

pub fn repeat_loop() -> AnyView {
    svg(
        r#"<path d="M3 7a4 4 0 0 1 4-4h5M10 1.5 12 3l-2 1.5M13 9a4 4 0 0 1-4 4H4M6 14.5 4 13l2-1.5"/>"#,
    )
}

pub fn sound() -> AnyView {
    svg(r#"<path d="M3 6.5h2.5L9 3.5v9l-3.5-3H3z"/><path d="M11.5 6a3 3 0 0 1 0 4"/>"#)
}

pub fn sound_off() -> AnyView {
    svg(r#"<path d="M3 6.5h2.5L9 3.5v9l-3.5-3H3z"/><path d="m11 6.5 3 3M14 6.5l-3 3"/>"#)
}

pub fn fullscreen() -> AnyView {
    svg(r#"<path d="M3 6V3h3M10 3h3v3M13 10v3h-3M6 13H3v-3"/>"#)
}

/// Lettres choisies dans un texte (portée « Sélection » du panneau Styles, D-233).
pub fn text_select() -> AnyView {
    svg(
        r#"<path d="M2.5 4h11M2.5 8h3M10.5 8h3M2.5 12h7"/><rect x="5.5" y="6" width="5" height="4" rx="1"/>"#,
    )
}

/// Effacer la mise en forme (T barré).
pub fn clear_format() -> AnyView {
    svg(r#"<path d="M4 3.5h8M8 3.5l-2 9M3 3l10 10"/>"#)
}

/// Exposant.
pub fn superscript() -> AnyView {
    svg(
        r#"<path d="M2.5 5.5l6 7M8.5 5.5l-6 7M11 4.2c.2-.6.7-1 1.3-1 .8 0 1.3.5 1.3 1.1 0 1.1-2.6 1.6-2.6 3.2h2.6"/>"#,
    )
}

/// Indice.
pub fn subscript() -> AnyView {
    svg(
        r#"<path d="M2.5 3.5l6 7M8.5 3.5l-6 7M11 10.2c.2-.6.7-1 1.3-1 .8 0 1.3.5 1.3 1.1 0 1.1-2.6 1.6-2.6 3.2h2.6"/>"#,
    )
}

/// Surlignage (marqueur).
pub fn highlight() -> AnyView {
    svg(r#"<path d="M9.5 2.5l4 4-6 6H3.5v-4zM2.5 14h11"/>"#)
}

/// Interlettrage.
pub fn letter_spacing() -> AnyView {
    svg(r#"<path d="M5 9.5 7 3.5l2 6M5.6 7.7h2.8M2 12.5h12M2 11v3M14 11v3"/>"#)
}
