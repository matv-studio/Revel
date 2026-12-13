//! Commandes d'édition. Chaque commande appliquée renvoie la commande inverse.

use revel_model::ids::{node_id, walk};
use revel_model::{Attr, Breakpoint, Decl, ImageNode, Node, Site, StyleItem};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Transitions entre les pages acceptées (mêmes noms que `revel_render::transitions::KINDS`).
pub const PAGE_TRANSITIONS: &[&str] = &[
    "fade", "slide", "slide-up", "push", "zoom", "blur", "wipe", "curtain", "flip",
];

use crate::EditError;
use crate::address::{self, Parent, Target};

/// Rangement de l'éditeur concerné par [`Command::SetShelf`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShelfKind {
    Media,
    Components,
    Pages,
}

/// Modification du document de site. Sérialisable : la même commande vient de l'interface, de la
/// ligne de commande ou du serveur MCP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    /// Donne une valeur à un attribut (`None` : attribut booléen), créé à la fin s'il n'existe pas.
    SetAttr {
        at: Target,
        name: String,
        #[serde(default)]
        value: Option<String>,
    },
    /// Retire un attribut (par son nom).
    RemoveAttr { at: Target, name: String },
    /// Insère un attribut à une position (inverse d'un retrait).
    InsertAttr {
        at: Target,
        index: usize,
        attr: Attr,
    },
    /// Retire l'attribut d'une position (inverse d'une insertion).
    RemoveAttrAt { at: Target, index: usize },
    /// Change la balise d'un élément (`div` -> `section`).
    SetTag { at: Target, tag: String },
    /// Remplace un nœud texte.
    SetText {
        parent: Parent,
        index: usize,
        text: String,
    },
    /// Remplace un nœud quelconque à une position (expression, HTML, affectation…).
    Replace {
        parent: Parent,
        index: usize,
        node: Node,
    },
    /// Remplace les paramètres d'une image (l'identifiant est conservé).
    SetImage { at: Target, image: ImageNode },
    /// Change l'expression d'une condition ou d'une boucle (`cond` ou `expr`/`item`).
    SetLogic {
        at: Target,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cond: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expr: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        item: Option<String>,
    },
    /// Insère un nœud (et ses enfants) à une position.
    Insert {
        parent: Parent,
        index: usize,
        node: Node,
    },
    /// Supprime un nœud structurel.
    Remove { at: Target },
    /// Supprime le nœud d'une position.
    RemoveAt { parent: Parent, index: usize },
    /// Déplace un nœud ; `index` est la position dans la liste d'arrivée, après le retrait.
    Move {
        at: Target,
        to: Parent,
        index: usize,
    },
    /// Variable d'une page (`None` : supprimée).
    /// Réglage d'un gabarit (modèle des pages d'une collection) : classe du corps, thème, type
    /// de partage ; `None` : retiré.
    SetLayoutProp {
        layout: String,
        key: String,
        #[serde(default)]
        value: Option<Value>,
    },
    SetPageProp {
        page: String,
        key: String,
        #[serde(default)]
        value: Option<Value>,
    },
    /// Suite de commandes appliquées ensemble (annulées ensemble).
    Batch { commands: Vec<Command> },
    /// Duplique un nœud (copie insérée après lui, nouveaux identifiants).
    Duplicate { at: Target },
    /// Enveloppe un nœud dans un nouvel élément.
    Wrap { at: Target, tag: String },
    /// Insère un élément du panneau « Ajouter » ; `text` : texte par défaut (traduit).
    /// `per_layer` (styles par calque, D-207) : un bloc prêt à l'emploi arrive sans classes
    /// partagées, ses boîtes avec leurs propres réglages, ses textes avec les styles de texte du
    /// site (créés s'il n'en a pas d'égaux).
    InsertPreset {
        parent: Parent,
        index: usize,
        preset: crate::make::Preset,
        #[serde(default)]
        text: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        per_layer: bool,
    },
    /// Change la fonction d'un outil (D-172) : l'élément est remplacé par une autre forme du même
    /// outil (vidéo, lecteur vidéo, média des éléments survolés ; carrousel ou diaporama ; image ou
    /// révélation au survol), sa source (adresse du média, image de couverture) reprise.
    ConvertPreset {
        parent: Parent,
        index: usize,
        preset: crate::make::Preset,
        #[serde(default)]
        text: String,
    },
    /// Déclaration d'une règle de style (dernière occurrence de la propriété) : valeur changée sur
    /// place, ajoutée à la fin si absente, retirée si `value` vaut `None`.
    SetDecl {
        rule: String,
        prop: String,
        #[serde(default)]
        value: Option<String>,
        #[serde(default)]
        important: bool,
    },
    /// Insère une déclaration à une position (inverse d'un retrait).
    InsertDecl {
        rule: String,
        index: usize,
        decl: Decl,
    },
    /// Retire la déclaration d'une position (inverse d'un ajout).
    RemoveDeclAt { rule: String, index: usize },
    /// Change le sélecteur d'une règle.
    SetSelector { rule: String, selector: String },
    /// Insère un élément de la feuille de style (règle, commentaire, bloc brut) à une position.
    InsertStyle { index: usize, item: StyleItem },
    /// Retire l'élément de la feuille de style d'une position.
    RemoveStyleAt { index: usize },
    /// Supprime une règle de style.
    RemoveRule { rule: String },
    /// Renomme une classe partout : règles de la feuille du site, éléments des pages, gabarits et
    /// composants, cibles des interactions (D-113). Refusé si le nouveau nom est déjà une classe.
    RenameClass { from: String, to: String },
    /// Renomme une variable du site (`--step-3` -> `--titre-l`) partout : déclarations, valeurs
    /// qui la lisent, styles écrits sur les éléments. Noms sans `--`. Refusé si le nouveau nom
    /// est déjà une variable.
    RenameVariable { from: String, to: String },
    /// Texte d'une valeur liée (D-19) : fichier de données, en-tête d'un contenu, variable de page
    /// ou de gabarit. Appliquée par le cœur, qui écrit le fichier (`apply` la refuse).
    SetBound {
        binding: crate::canvas::Binding,
        value: String,
    },
    /// Champ de l'en-tête d'un contenu de collection (`value: None` : champ retiré). Appliquée par
    /// le cœur, qui réécrit seulement ce champ dans le fichier ; inverse : `WriteEntry` (texte
    /// exact du fichier avant la modification).
    SetEntryField {
        folder: String,
        file: String,
        key: String,
        #[serde(default)]
        value: Option<Value>,
    },
    /// Texte (Markdown) d'un contenu, après son en-tête. Appliquée par le cœur.
    SetEntryBody {
        folder: String,
        file: String,
        body: String,
    },
    /// Nouveau contenu : en-tête (`data`, objet) et texte. Appliquée par le cœur ; refusée si le
    /// fichier existe.
    CreateEntry {
        folder: String,
        file: String,
        data: Value,
        #[serde(default)]
        body: String,
    },
    /// Fichier d'un contenu remplacé par un texte exact (`None` : supprimé) : suppression, et
    /// inverse des commandes de contenu (fichier rétabli octet pour octet). Appliquée par le cœur.
    WriteEntry {
        folder: String,
        file: String,
        #[serde(default)]
        text: Option<String>,
    },
    /// Adresse remplacée dans le fichier d'un contenu (en-tête et texte), partout où elle est
    /// écrite, la mise en forme du fichier gardée (plan du site, D-107). Appliquée par le cœur ;
    /// inverse : `WriteEntry` (texte exact d'avant).
    ReplaceInEntry {
        folder: String,
        file: String,
        find: String,
        replace: String,
    },
    /// Champ d'une collection dans `.pages.yml`, le schéma partagé avec Pages CMS (D-27) :
    /// modification fusionnée (objets fusionnés clé par clé, `null` : clé retirée) ; le nom du
    /// champ ne change pas. Appliquée par le cœur, qui
    /// ajoute au besoin la collection au fichier (ou le crée) ; inverse : `WriteCmsConfig` (texte
    /// exact du fichier avant la modification).
    SetCmsField {
        folder: String,
        field: String,
        patch: Value,
    },
    /// Nouveau champ (définition de Pages CMS) à la position donnée, sinon à la fin.
    AddCmsField {
        folder: String,
        def: Value,
        #[serde(default)]
        index: Option<usize>,
    },
    /// Champ retiré du schéma ; les valeurs restent dans les contenus.
    RemoveCmsField { folder: String, field: String },
    /// Champ déplacé à la position donnée de la liste.
    MoveCmsField {
        folder: String,
        field: String,
        index: usize,
    },
    /// Réglages d'une collection (libellé, colonnes et tri du tableau…) : modification fusionnée
    /// comme pour `SetCmsField`.
    SetCmsCollection { folder: String, patch: Value },
    /// Nouvelle collection de contenus : collection du site (dossier `folder`, sans page par
    /// contenu) et sa description dans `.pages.yml` (libellé, champs). Appliquée par le cœur ;
    /// inverse : `RemoveCmsCollection`.
    CreateCmsCollection {
        id: String,
        label: String,
        folder: String,
        fields: Value,
    },
    /// Collection retirée du site (ses contenus restent sur le disque) et `.pages.yml` remplacé
    /// par un texte exact (`None` : supprimé) : inverse de `CreateCmsCollection`.
    RemoveCmsCollection {
        id: String,
        #[serde(default)]
        config: Option<String>,
    },
    /// `.pages.yml` remplacé par un texte exact (`None` : supprimé) : inverse des commandes de
    /// schéma. Appliquée par le cœur.
    WriteCmsConfig {
        #[serde(default)]
        text: Option<String>,
    },
    /// Nouvelle page, insérée à la position `index` de la liste (à la fin si elle est plus
    /// courte). Refusée si l'identifiant ou l'adresse est pris, ou si un nœud reprend un
    /// identifiant existant.
    AddPage {
        page: revel_model::Page,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
    },
    /// Page supprimée (inverse : `AddPage` à sa place).
    RemovePage { id: String },
    /// Adresse d'une page (refusée si invalide ou prise par une autre page).
    SetPagePath { id: String, path: String },
    /// Page en brouillon (non publiée) ou publiée.
    SetPageDraft { id: String, draft: bool },
    /// Nom d'une page dans Revel (`None` : titre ou adresse).
    SetPageName { id: String, name: Option<String> },
    /// Pages des contenus d'une collection (comme la page de collection de Webflow) : adresse de
    /// chaque contenu (`/projets/{{ slug }}/`) et gabarit modèle ; `None` : pas de page.
    SetCollectionPages {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<String>,
    },
    /// Réglages entiers d'une collection du site (adresse et gabarit de ses pages, tri, filtre,
    /// variables, champs), par exemple apportés par un import (D-218). Inverse : les anciens.
    SetCollectionDef {
        id: String,
        def: Box<revel_model::Collection>,
    },
    /// Redirections du site remplacées.
    SetRedirects {
        redirects: Vec<revel_model::Redirect>,
    },
    /// Référencement du site (plan du site, `robots.txt`).
    SetSeoSettings { seo: Box<revel_model::SeoSettings> },
    /// Formulaires du site (5.8) : adresse de réception, objet, message après l'envoi.
    SetFormSettings { forms: revel_model::FormSettings },
    /// Styles de texte nommés du site (D-207) : noms et classes (leurs règles sont dans la feuille).
    SetTextStyles { styles: Vec<revel_model::TextStyle> },
    /// Thèmes de couleurs du site (D-207).
    SetThemes { themes: Vec<revel_model::Theme> },
    /// Transition entre les pages (6.4) : `fade`, `slide` ; `None` : aucune.
    SetPageTransition {
        #[serde(default)]
        transition: Option<String>,
    },
    /// Défilement doux du site (D-110).
    SetSmoothScroll { on: bool },
    /// Thème à la première visite (D-168) : `dark`, `light`, un thème ajouté (D-207), ou `None`
    /// (appareil du visiteur).
    SetDefaultScheme {
        #[serde(default)]
        scheme: Option<String>,
    },
    /// Flux RSS des collections (adresse en `.xml`, collection existante).
    SetFeeds {
        #[serde(default)]
        feeds: Vec<revel_model::FeedSettings>,
    },
    /// Flux d'autres sites reliés aux collections (D-167) : liste entière remplacée.
    SetFeedSources {
        #[serde(default)]
        sources: Vec<revel_model::FeedSource>,
    },
    /// Information du site (valeur des données globales du document, `site.email`,
    /// `site.menus.principal`) : chemin de clés, valeur ; `None` : retirée. Les objets
    /// intermédiaires sont créés au besoin ; l'inverse retire ce qui a été créé.
    SetGlobal {
        path: Vec<String>,
        #[serde(default)]
        value: Option<Value>,
    },
    /// Nom affiché d'une information du site (chemin `address.city`) ; `None` : nom par défaut.
    SetSiteLabel {
        path: String,
        #[serde(default)]
        label: Option<String>,
    },
    /// Identité du site (3.9) : nom, adresse publique (`https://…`, sans `/` final ; vide :
    /// aucune), langue principale (code valide, différent des autres langues), typographie
    /// (`fr` ou aucune).
    SetSiteInfo {
        name: String,
        #[serde(default)]
        base_url: Option<String>,
        default_locale: String,
        #[serde(default)]
        typography: Option<String>,
    },
    /// Fichiers du site déplacés (chemins relatifs au dossier du site : de, vers). Appliquée par
    /// le cœur : polices mises en place ou rangées dans `.revel/`, de façon annulable.
    MoveFiles { moves: Vec<(String, String)> },
    /// Filtre du site écrit dans `site.revel.json` (`None` : retiré) ; 3.12 : format du titre de
    /// l'onglet.
    SetFilter {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        filter: Option<revel_model::CustomFilter>,
    },
    /// Code ajouté (3.9) : au site (`page` absent) ou à une page.
    SetCode {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        page: Option<String>,
        code: revel_model::CustomCode,
    },
    /// Valeur d'un fichier de données (`binding` : source `data`, chemin jusqu'à la clé), clé
    /// créée au besoin, retirée avec `None`. Appliquée par le cœur ; inverse : `WriteDataFile`.
    SetDataValue {
        binding: crate::canvas::Binding,
        #[serde(default)]
        value: Option<Value>,
    },
    /// Fichier de données (chemin relatif au projet) remplacé par un texte exact (`None` : fichier
    /// retiré). Appliquée par le cœur.
    WriteDataFile {
        file: String,
        #[serde(default)]
        text: Option<String>,
    },
    /// Nouveau gabarit, inséré à la position `index` de la liste (à la fin si elle est plus
    /// courte). Refusé si l'identifiant est pris.
    AddLayout {
        layout: revel_model::Layout,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
    },
    /// Gabarit retiré ; refusé s'il sert de parent à un autre gabarit ou à une page.
    RemoveLayout { id: String },
    /// Texte alternatif par défaut d'un média (`None` ou vide : retiré).
    SetMediaAlt { url: String, alt: Option<String> },
    /// « Do not optimize » d'un fichier des médias (D-226) : publié tel quel partout où il sert.
    SetMediaNative { url: String, native: bool },
    /// Nouveau composant, inséré à la position `index` de la liste (à la fin si elle est plus
    /// courte). Refusé si l'identifiant est pris ou si un nœud reprend un identifiant existant.
    AddComponent {
        component: revel_model::Component,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
    },
    /// Composant retiré ; refusé s'il est encore utilisé.
    RemoveComponent { id: String },
    /// Nom d'un composant dans Revel (`None` : fin de l'identifiant).
    SetComponentName { id: String, name: Option<String> },
    /// Repère des utilisations d'un composant dans les calques (D-217) : propriétés montrées à
    /// côté de son nom (vide : choix de Revel).
    SetComponentLabel { id: String, from: Vec<String> },
    /// Contenu d'un composant remplacé (mêmes identifiants pour les nœuds gardés).
    SetComponentBody { id: String, body: Vec<Node> },
    /// Propriétés d'un composant remplacées (noms valides, chacun une seule fois).
    SetComponentProps {
        id: String,
        props: Vec<revel_model::PropDef>,
    },
    /// Contenu d'un gabarit remplacé (mêmes identifiants pour les nœuds gardés).
    SetLayoutBody { id: String, body: Vec<Node> },
    /// Propriétés d'un gabarit remplacées (valeurs choisies par chaque page qui l'utilise ;
    /// noms valides, chacun une seule fois).
    SetLayoutFields {
        id: String,
        fields: Vec<revel_model::PropDef>,
    },
    /// Valeur d'une propriété pour une utilisation de composant (expression : `"Titre"`,
    /// `p.data.title`, `true`) ; `None` : valeur par défaut du composant.
    SetUseArg {
        at: Target,
        name: String,
        value: Option<String>,
    },
    /// Variantes d'un composant remplacées (ajout, renommage, retrait, ordre).
    SetComponentVariants {
        id: String,
        variants: Vec<revel_model::Variant>,
    },
    /// Variante choisie pour une utilisation de composant (`None` : variante principale).
    SetUseVariant {
        at: Target,
        #[serde(default)]
        variant: Option<String>,
    },
    /// Crée le composant `id` à partir d'un nœud : le nœud devient son contenu et une utilisation
    /// du composant prend sa place.
    MakeComponent {
        at: Target,
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Identifiant de l'utilisation créée (libre) : connu d'avance, il permet d'enchaîner
        /// d'autres commandes sur elle dans la même étape (D-193). Sinon tiré au hasard.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        use_id: Option<String>,
    },
    /// Utilisation de composant remplacée par une copie de son contenu (nouveaux identifiants),
    /// valeurs des propriétés écrites dedans.
    Detach { at: Target },
    /// Rangement de l'éditeur remplacé (dossiers et éléments rangés des médias ou des composants).
    SetShelf {
        kind: ShelfKind,
        shelf: revel_model::Shelf,
    },
    /// Positions des nœuds du plan du site (`None` : rangé d'après les adresses), D-103.
    SetMapPositions {
        positions: BTreeMap<String, Option<[i32; 2]>>,
    },
    /// Largeur d'un point de rupture changée ; les règles de style écrites pour lui suivent
    /// (`@media` réécrite). La largeur reste entre celles des points voisins du même sens (ordre
    /// de la cascade inchangé).
    ResizeBreakpoint { id: String, width: u32 },
    /// Remplace la liste des points de rupture du site (la base `desktop` reste la première).
    SetBreakpoints { breakpoints: Vec<Breakpoint> },
    /// Nouvelle règle pour `selector` et `media`, placée dans la cascade (après les règles du même
    /// sélecteur pour des écrans plus larges).
    AddRule {
        selector: String,
        #[serde(default)]
        media: Option<String>,
        #[serde(default)]
        decls: Vec<Decl>,
    },
    /// Nouvelle langue du site (3.8), insérée à la position `index` (à la fin par défaut). Code
    /// valide, différent de la langue principale et des autres langues.
    AddLocale {
        locale: revel_model::Locale,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
    },
    /// Langue retirée, avec ses textes traduits (les fichiers de la langue restent sur le disque).
    RemoveLocale { code: String },
    /// Nom affiché et état d'une langue (`draft` : non publiée).
    SetLocale {
        code: String,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        draft: bool,
    },
    /// Traduction d'un texte écrit dans les pages (`source` : texte de la langue principale) ;
    /// `None` ou vide : traduction retirée.
    SetTranslation {
        locale: String,
        source: String,
        #[serde(default)]
        text: Option<String>,
        /// Traduction automatique, à relire (D-36) ; saisie : marque retirée.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        machine: bool,
    },
    /// Marques « traduction automatique à relire » posées (`on`) ou retirées (clés de
    /// [`revel_model::Locale::machine`]).
    MarkMachine {
        locale: String,
        keys: Vec<String>,
        on: bool,
    },
    /// Textes des fichiers de données gardés tels quels (clés `data:<chemin>` de
    /// [`revel_model::Locale::kept`]) posés (`on`) ou retirés.
    MarkKept {
        locale: String,
        keys: Vec<String>,
        on: bool,
    },
    /// Mots gardés tels quels par la traduction automatique (réglages du site).
    SetNoTranslate { terms: Vec<String> },
    /// Traduction du texte écrit à un endroit (canevas, inspecteur), remplacée par
    /// `SetTranslation` avec le texte de la langue principale.
    Translate {
        locale: String,
        place: crate::locale::TextPlace,
        text: String,
    },
}

/// Remplace une commande « d'intention » (dupliquer, envelopper, ajouter un élément ou une règle) par les commandes
/// concrètes équivalentes, avec leurs nouveaux identifiants. C'est la forme concrète qui est
/// enregistrée dans l'historique : rétablir redonne exactement les mêmes identifiants.
pub fn expand(site: &Site, cmd: &Command) -> Result<Command, EditError> {
    Ok(match cmd {
        Command::Duplicate { at } => crate::make::duplicate(site, at)?.0,
        Command::MakeComponent {
            at,
            id,
            name,
            use_id,
        } => crate::make::make_component(site, at, id, name.clone(), use_id.as_deref())?.0,
        Command::Detach { at } => crate::make::detach(site, at)?,
        Command::Translate {
            locale,
            place,
            text,
        } => {
            if site.locale(locale).is_none() {
                return Err(EditError::InvalidLocale(locale.clone()));
            }
            Command::SetTranslation {
                locale: locale.clone(),
                source: crate::locale::source_at(site, place)?,
                text: Some(text.clone()),
                machine: false,
            }
        }
        Command::Wrap { at, tag } => {
            if !valid_tag(tag) {
                return Err(EditError::InvalidTag(tag.clone()));
            }
            crate::make::wrap(site, at, tag)?.0
        }
        Command::InsertPreset {
            parent,
            index,
            preset,
            text,
            per_layer,
        } => {
            let insert = Command::Insert {
                parent: parent.clone(),
                index: *index,
                node: preset.node(site, text),
            };
            // Règles de style de l'élément que le site n'a pas encore (après l'insertion : leurs
            // identifiants tiennent compte des nouveaux nœuds).
            // Tablette et téléphone : point de rupture le plus large du site.
            let narrow = site
                .breakpoints
                .iter()
                .filter(|b| b.max_width.is_some())
                .max_by_key(|b| b.max_width)
                .and_then(|b| b.media());
            let rules: Vec<Command> = if site.stylesheet.is_some() {
                let base = preset.rules().into_iter().map(|(s, d)| (s, d, None));
                let small = narrow
                    .iter()
                    .flat_map(|m| {
                        preset
                            .narrow_rules()
                            .into_iter()
                            .map(move |(s, d)| (s, d, Some(m.clone())))
                    })
                    .collect::<Vec<_>>();
                // Styles par calque : toutes les règles du bloc, ses classes renommées plus bas
                // si le site les a déjà.
                let fresh = *per_layer && preset.block().is_some();
                base.chain(small)
                    .filter(|(sel, _, media)| {
                        fresh
                            || !site
                                .style_rules()
                                .any(|r| r.selector == *sel && r.media == *media)
                    })
                    .map(|(sel, decls, media)| Command::AddRule {
                        selector: sel.to_string(),
                        media,
                        decls: decls
                            .into_iter()
                            .map(|(p, v)| Decl {
                                prop: p.into(),
                                value: v.into(),
                                important: false,
                            })
                            .collect(),
                    })
                    .collect()
            } else {
                Vec::new()
            };
            // Couleurs des blocs (`var(--bloc-accent, #2f6fed)`) : variables du site que le site
            // n'a pas encore, déclarées dans `:root` avec leur valeur de secours, pour qu'elles se
            // règlent dans Paramètres › Couleurs et dans le sélecteur de couleur.
            let declared = crate::styleaudit::site_variables(site);
            let mut missing: Vec<(String, String)> = Vec::new();
            if site.stylesheet.is_some() {
                for (_, decls) in preset.rules().into_iter().chain(preset.narrow_rules()) {
                    for (_, v) in decls {
                        for (name, value) in crate::styleaudit::var_fallbacks(v) {
                            if !declared.contains(&name) && !missing.iter().any(|(n, _)| *n == name)
                            {
                                missing.push((name, value));
                            }
                        }
                    }
                }
            }
            let mut rules = rules;
            if !missing.is_empty() {
                rules.push(Command::AddRule {
                    selector: ":root".into(),
                    media: None,
                    decls: missing
                        .into_iter()
                        .map(|(n, v)| Decl {
                            prop: format!("--{n}"),
                            value: v,
                            important: false,
                        })
                        .collect(),
                });
            }
            let mut commands = vec![insert];
            commands.extend(rules);
            // Styles par calque : le bloc posé passe aux réglages propres (sur une copie du site,
            // ses nouveaux éléments seuls).
            if *per_layer && preset.block().is_some() {
                // Classes du bloc que le site a déjà (bloc posé deux fois, ou site à classes) :
                // renommées, pour que ce bloc ne partage rien avec les autres.
                let mut taken: std::collections::BTreeSet<String> = crate::classes::inventory(site)
                    .into_iter()
                    .map(|c| c.name)
                    .collect();
                for r in site.style_rules() {
                    taken.extend(crate::classes::selector_classes(&r.selector));
                }
                taken.extend(site.settings.text_styles.iter().map(|t| t.class.clone()));
                let mut mine: std::collections::BTreeSet<String> =
                    std::collections::BTreeSet::new();
                if let Some(Command::Insert { node, .. }) = commands.first() {
                    revel_model::ids::walk(std::slice::from_ref(node), &mut |n| {
                        if let Some((v, _)) = crate::classes::node_classes(n) {
                            mine.extend(v.split_whitespace().map(str::to_string));
                        }
                    });
                }
                for c in commands.iter().skip(1) {
                    if let Command::AddRule { selector, .. } = c {
                        mine.extend(crate::classes::selector_classes(selector));
                    }
                }
                // Règles communes aux blocs qui ne visent rien dans celui-ci : laissées.
                let used: std::collections::BTreeSet<String> = match commands.first() {
                    Some(Command::Insert { node, .. }) => {
                        let mut u = std::collections::BTreeSet::new();
                        revel_model::ids::walk(std::slice::from_ref(node), &mut |n| {
                            if let Some((v, _)) = crate::classes::node_classes(n) {
                                u.extend(v.split_whitespace().map(str::to_string));
                            }
                        });
                        u
                    }
                    _ => Default::default(),
                };
                commands.retain(|c| match c {
                    Command::AddRule { selector, .. } => crate::classes::selector_classes(selector)
                        .iter()
                        .all(|x| used.contains(x) || crate::classes::is_state(x)),
                    _ => true,
                });
                mine.retain(|c| used.contains(c));
                let mut map: Vec<(String, String)> = Vec::new();
                for c in &mine {
                    if !taken.contains(c) || crate::classes::is_state(c) || c.starts_with('{') {
                        continue;
                    }
                    let mut k = 2;
                    let new = loop {
                        let n = format!("{c}-{k}");
                        if !taken.contains(&n) && !mine.contains(&n) {
                            break n;
                        }
                        k += 1;
                    };
                    taken.insert(new.clone());
                    map.push((c.clone(), new));
                }
                if !map.is_empty() {
                    if let Some(Command::Insert { node, .. }) = commands.first_mut() {
                        crate::classes::rename_in(std::slice::from_mut(node), &map);
                    }
                    for c in commands.iter_mut().skip(1) {
                        if let Command::AddRule { selector, .. } = c {
                            for (f, t) in &map {
                                *selector = crate::classes::replace_token(selector, f, t, true);
                            }
                        }
                    }
                }
                // Règles ajoutées avec leurs identifiants (sinon tirés à l'application, différents
                // de ceux de la copie sur laquelle la conversion est calculée).
                let mut ids = site.node_ids();
                if let Some(Command::Insert { node, .. }) = commands.first() {
                    revel_model::ids::walk(std::slice::from_ref(node), &mut |n| {
                        if let Some(id) = revel_model::ids::node_id(n) {
                            ids.insert(id.to_string());
                        }
                    });
                }
                let mut at = site.stylesheet.as_ref().map(|s| s.items.len()).unwrap_or(0);
                for c in commands.iter_mut().skip(1) {
                    if let Command::AddRule {
                        selector,
                        media,
                        decls,
                    } = c
                    {
                        let id = revel_model::ids::fresh(&ids);
                        ids.insert(id.clone());
                        *c = Command::InsertStyle {
                            index: at,
                            item: revel_model::StyleItem::Rule(revel_model::StyleRule {
                                id: Some(id),
                                selector: selector.clone(),
                                media: media.clone(),
                                decls: decls.clone(),
                            }),
                        };
                        at += 1;
                    }
                }
                let mut tmp = site.clone();
                let before = site.node_ids();
                apply(
                    &mut tmp,
                    &Command::Batch {
                        commands: commands.clone(),
                    },
                )?;
                let added: std::collections::BTreeSet<String> =
                    tmp.node_ids().difference(&before).cloned().collect();
                commands.extend(crate::convert::to_layers_in(&tmp, &added));
            }
            if commands.len() == 1 {
                commands.remove(0)
            } else {
                expand(site, &Command::Batch { commands })?
            }
        }
        Command::ConvertPreset {
            parent,
            index,
            preset,
            text,
        } => {
            let old = address::list(site, parent)?
                .get(*index)
                .cloned()
                .ok_or(EditError::Index(*index))?;
            let media = crate::make::media_of(&old);
            // Classes, texte alternatif, attributs et réglages de l'élément repris (sans ceux des
            // outils : classes de l'ancienne et de la nouvelle forme).
            let own = crate::make::tool_classes(
                site,
                &crate::make::tool_preset(&old)
                    .into_iter()
                    .chain([*preset])
                    .collect::<Vec<_>>(),
            );
            let frame = crate::make::frame_of(&old, &own);
            let mut ins = expand(
                site,
                &Command::InsertPreset {
                    parent: parent.clone(),
                    index: *index,
                    preset: *preset,
                    text: text.clone(),
                    per_layer: false,
                },
            )?;
            fn patch(c: &mut Command, media: &crate::make::Media, frame: &crate::make::Frame) {
                match c {
                    Command::Insert { node, .. } => {
                        crate::make::carry_media(node, media);
                        crate::make::carry_frame(node, frame);
                    }
                    Command::Batch { commands } => {
                        if let Some(first) = commands.first_mut() {
                            patch(first, media, frame);
                        }
                    }
                    _ => {}
                }
            }
            patch(&mut ins, &media, &frame);
            Command::Batch {
                commands: vec![
                    Command::RemoveAt {
                        parent: parent.clone(),
                        index: *index,
                    },
                    ins,
                ],
            }
        }
        Command::AddRule {
            selector,
            media,
            decls,
        } => {
            let selector = crate::style::checked_selector(selector)?;
            let media = media
                .as_deref()
                .map(crate::style::checked_media)
                .transpose()?;
            let items = crate::style::items(site)?;
            // Règle déjà présente (deux réglages envoyés avant que le premier ne l'ait créée) :
            // ses valeurs sont réglées, pas de seconde règle identique.
            let existing = items.iter().rev().find_map(|i| match i {
                StyleItem::Rule(r) if r.selector == selector && r.media == media => r.id.clone(),
                _ => None,
            });
            if let Some(rule) = existing {
                return expand(
                    site,
                    &Command::Batch {
                        commands: decls
                            .iter()
                            .map(|d| Command::SetDecl {
                                rule: rule.clone(),
                                prop: d.prop.clone(),
                                value: Some(d.value.clone()),
                                important: d.important,
                            })
                            .collect(),
                    },
                );
            }
            let index = revel_style::insertion_index(items, &selector, media.as_deref());
            Command::InsertStyle {
                index,
                item: StyleItem::Rule(revel_model::StyleRule {
                    id: Some(revel_model::ids::fresh(&site.node_ids())),
                    selector,
                    media,
                    decls: decls.clone(),
                }),
            }
        }
        Command::Batch { commands } => {
            // Les intentions d'une suite sont développées au fur et à mesure (identifiants libres
            // compte tenu des commandes précédentes) : développement sur une copie.
            let mut scratch = site.clone();
            let mut out = Vec::with_capacity(commands.len());
            for c in commands {
                let e = expand(&scratch, c)?;
                // Commande appliquée par le cœur (fichiers du projet) : sans effet sur la copie.
                match apply(&mut scratch, &e) {
                    Ok(_) => {}
                    // Nouvelle collection : présente sur la copie pour la suite (ses pages).
                    Err(EditError::External) => {
                        if let Command::CreateCmsCollection { id, folder, .. } = &e
                            && !scratch.collections.iter().any(|c| &c.id == id)
                        {
                            scratch.collections.push(revel_model::Collection {
                                id: id.clone(),
                                source: revel_model::CollectionSource::Folder,
                                folder: folder.clone(),
                                path: None,
                                layout: None,
                                props: Default::default(),
                                filter: None,
                                sort: None,
                                fields: Vec::new(),
                            });
                        }
                    }
                    Err(err) => return Err(err),
                }
                out.push(e);
            }
            Command::Batch { commands: out }
        }
        other => other.clone(),
    })
}

/// Adresse de page valide et libre (`except` : la page qui la porte déjà).
fn check_page_path(site: &Site, path: &str, except: Option<&String>) -> Result<(), EditError> {
    if !revel_model::valid_page_path(path) {
        return Err(EditError::InvalidPath(path.to_string()));
    }
    // Adresses des autres langues réservées (`/en/…`).
    if site.locale_of_url(path).is_some() {
        return Err(EditError::PathTaken(path.to_string()));
    }
    if site
        .pages
        .iter()
        .any(|p| p.path == path && Some(&p.id) != except)
    {
        return Err(EditError::PathTaken(path.to_string()));
    }
    Ok(())
}

/// Un composant ne peut pas être placé dans lui-même (ni dans un composant qu'il utilise).
fn check_self_use(site: &Site, owner: &crate::Owner, n: &Node) -> Result<(), EditError> {
    let mut bad = None;
    walk(std::slice::from_ref(n), &mut |x| {
        if let Node::Use { component, .. } = x
            && !crate::make::can_use_in(site, owner, component)
        {
            bad.get_or_insert_with(|| component.clone());
        }
    });
    match bad {
        Some(c) => Err(EditError::SelfUse(c)),
        None => Ok(()),
    }
}

/// Propriétés d'un composant : noms valides, chacun une seule fois.
fn check_props(props: &[revel_model::PropDef]) -> Result<(), EditError> {
    let mut seen = std::collections::HashSet::new();
    for p in props {
        if !revel_model::valid_prop_name(&p.name) || !seen.insert(p.name.as_str()) {
            return Err(EditError::InvalidProp(p.name.clone()));
        }
    }
    Ok(())
}

/// Attributs d'un élément, ou ceux d'une utilisation de composant (posés sur l'élément racine du
/// composant pour cette utilisation : animations, classe, ancre).
/// Attributs du nœud visé : élément, utilisation de composant ou image optimisée (D-223), par le
/// seul accès commun [`Node::attrs_mut`].
fn element_attrs<'a>(site: &'a mut Site, at: &Target) -> Result<&'a mut Vec<Attr>, EditError> {
    address::node_mut(site, at)?
        .attrs_mut()
        .ok_or_else(|| EditError::NotAnElement(at.node.clone()))
}

/// Classes d'une image optimisée : tenues par son raccourci (`class`, une expression), pas par
/// ses attributs. Une commande d'attribut `class` y est menée là ; renvoie l'inverse.
fn image_class(site: &mut Site, at: &Target, value: Option<Option<String>>) -> Option<Command> {
    let Ok(Node::Image(img)) = address::node_mut(site, at) else {
        return None;
    };
    let old = img.clone();
    let value = value.flatten().filter(|v| !v.trim().is_empty());
    img.attrs.retain(|a| a.name != "class");
    // `{{ expr }}` seul : l'expression elle-même ; texte simple : un texte ; classes calculées
    // (`a {% if … %}b{% endif %}`, `c--{{ … }}`) : attribut `class`, ajouté au rendu (D-223).
    img.class = None;
    if let Some(v) = value {
        let t = v.trim();
        let single = t
            .strip_prefix("{{")
            .and_then(|x| x.strip_suffix("}}"))
            .filter(|x| !x.contains("{{") && !x.contains("}}") && !x.contains("{%"));
        if let Some(e) = single {
            img.class = Some(e.trim().to_string());
        } else if t.contains("{{") || t.contains("{%") {
            img.attrs.push(Attr {
                name: "class".into(),
                value: Some(v.clone()),
                when: None,
            });
        } else {
            img.class = Some(crate::canvas::quote(t));
        }
    }
    Some(Command::SetImage {
        at: at.clone(),
        image: old,
    })
}

/// Identifiants contenus dans un nœud (lui compris).
fn ids_of(n: &Node) -> Vec<String> {
    let mut v = Vec::new();
    walk(std::slice::from_ref(n), &mut |x| {
        if let Some(id) = node_id(x) {
            v.push(id.to_string());
        }
    });
    v
}

/// Vérifie qu'un nœud à insérer n'introduit aucun identifiant déjà présent dans le site.
fn check_new_ids(site: &Site, n: &Node) -> Result<(), EditError> {
    let taken = site.node_ids();
    let mut seen = std::collections::HashSet::new();
    for id in ids_of(n) {
        if taken.contains(&id) || !seen.insert(id.clone()) {
            return Err(EditError::DuplicateId(id));
        }
    }
    Ok(())
}

/// Applique une commande et renvoie son inverse. En cas d'échec, le site est inchangé.
pub fn apply(site: &mut Site, cmd: &Command) -> Result<Command, EditError> {
    match cmd {
        Command::SetAttr { at, name, value } => {
            if name == "class"
                && let Some(inv) = image_class(site, at, Some(value.clone()))
            {
                return Ok(inv);
            }
            let attrs = element_attrs(site, at)?;
            match attrs.iter_mut().position(|a| &a.name == name) {
                Some(i) => {
                    let old = std::mem::replace(&mut attrs[i].value, value.clone());
                    Ok(Command::SetAttr {
                        at: at.clone(),
                        name: name.clone(),
                        value: old,
                    })
                }
                None => {
                    attrs.push(Attr {
                        name: name.clone(),
                        value: value.clone(),
                        when: None,
                    });
                    Ok(Command::RemoveAttrAt {
                        at: at.clone(),
                        index: attrs.len() - 1,
                    })
                }
            }
        }
        Command::RemoveAttr { at, name } => {
            if name == "class"
                && let Some(inv) = image_class(site, at, None)
            {
                return Ok(inv);
            }
            let attrs = element_attrs(site, at)?;
            let i = attrs
                .iter()
                .position(|a| &a.name == name)
                .ok_or_else(|| EditError::NotFound(format!("attribut {name}")))?;
            let attr = attrs.remove(i);
            Ok(Command::InsertAttr {
                at: at.clone(),
                index: i,
                attr,
            })
        }
        Command::InsertAttr { at, index, attr } => {
            let attrs = element_attrs(site, at)?;
            if *index > attrs.len() {
                return Err(EditError::Index(*index));
            }
            attrs.insert(*index, attr.clone());
            Ok(Command::RemoveAttrAt {
                at: at.clone(),
                index: *index,
            })
        }
        Command::RemoveAttrAt { at, index } => {
            let attrs = element_attrs(site, at)?;
            if *index >= attrs.len() {
                return Err(EditError::Index(*index));
            }
            let attr = attrs.remove(*index);
            Ok(Command::InsertAttr {
                at: at.clone(),
                index: *index,
                attr,
            })
        }
        Command::SetTag { at, tag } => {
            if !valid_tag(tag) {
                return Err(EditError::InvalidTag(tag.clone()));
            }
            match address::node_mut(site, at)? {
                Node::Element { tag: t, .. } => Ok(Command::SetTag {
                    at: at.clone(),
                    tag: std::mem::replace(t, tag.clone()),
                }),
                _ => Err(EditError::NotAnElement(at.node.clone())),
            }
        }
        Command::SetText {
            parent,
            index,
            text,
        } => {
            let list = address::list_mut(site, parent)?;
            match list.get_mut(*index) {
                Some(Node::Text { text: t }) => Ok(Command::SetText {
                    parent: parent.clone(),
                    index: *index,
                    text: std::mem::replace(t, text.clone()),
                }),
                Some(_) => Err(EditError::NotText(*index)),
                None => Err(EditError::Index(*index)),
            }
        }
        Command::Replace {
            parent,
            index,
            node,
        } => {
            let old = address::list(site, parent)?
                .get(*index)
                .cloned()
                .ok_or(EditError::Index(*index))?;
            // Les identifiants du nœud remplacé sont libérés avant la vérification.
            let freed: std::collections::HashSet<String> = ids_of(&old).into_iter().collect();
            let taken = site.node_ids();
            for id in ids_of(node) {
                if taken.contains(&id) && !freed.contains(&id) {
                    return Err(EditError::DuplicateId(id));
                }
            }
            let list = address::list_mut(site, parent)?;
            list[*index] = node.clone();
            Ok(Command::Replace {
                parent: parent.clone(),
                index: *index,
                node: old,
            })
        }
        Command::SetImage { at, image } => match address::node_mut(site, at)? {
            Node::Image(img) => {
                let mut new = image.clone();
                new.id = img.id.clone();
                let old = std::mem::replace(img, new);
                Ok(Command::SetImage {
                    at: at.clone(),
                    image: old,
                })
            }
            _ => Err(EditError::WrongKind(at.node.clone())),
        },
        Command::SetLogic {
            at,
            cond,
            expr,
            item,
        } => match address::node_mut(site, at)? {
            Node::If { cond: c, .. } => {
                let new = cond.clone().ok_or(EditError::WrongKind(at.node.clone()))?;
                Ok(Command::SetLogic {
                    at: at.clone(),
                    cond: Some(std::mem::replace(c, new)),
                    expr: None,
                    item: None,
                })
            }
            Node::Each {
                expr: e, item: i, ..
            } => {
                let old_e = expr.as_ref().map(|x| std::mem::replace(e, x.clone()));
                let old_i = item.as_ref().map(|x| std::mem::replace(i, x.clone()));
                Ok(Command::SetLogic {
                    at: at.clone(),
                    cond: None,
                    expr: old_e,
                    item: old_i,
                })
            }
            _ => Err(EditError::WrongKind(at.node.clone())),
        },
        Command::Insert {
            parent,
            index,
            node,
        } => {
            check_new_ids(site, node)?;
            check_self_use(site, &parent.owner, node)?;
            let list = address::list_mut(site, parent)?;
            if *index > list.len() {
                return Err(EditError::Index(*index));
            }
            list.insert(*index, node.clone());
            Ok(Command::RemoveAt {
                parent: parent.clone(),
                index: *index,
            })
        }
        Command::Remove { at } => {
            let (parent, index) = address::locate(site, at)?;
            apply(site, &Command::RemoveAt { parent, index })
        }
        Command::RemoveAt { parent, index } => {
            let list = address::list_mut(site, parent)?;
            if *index >= list.len() {
                return Err(EditError::Index(*index));
            }
            let node = list.remove(*index);
            Ok(Command::Insert {
                parent: parent.clone(),
                index: *index,
                node,
            })
        }
        Command::Move { at, to, index } => {
            let (from, from_index) = address::locate(site, at)?;
            // Interdit : déplacer un nœud dans lui-même ou dans un de ses descendants.
            if let Some(dest) = &to.node {
                let moved = address::node(site, at)?;
                if ids_of(moved).iter().any(|i| i == dest) {
                    return Err(EditError::InvalidMove);
                }
            }
            address::list(site, to)?; // destination valide avant toute modification
            if to.owner != at.owner {
                check_self_use(site, &to.owner, address::node(site, at)?)?;
            }
            let node = address::list_mut(site, &from)?.remove(from_index);
            let dest = match address::list_mut(site, to) {
                Ok(d) if *index <= d.len() => d,
                Ok(_) | Err(_) => {
                    // Remise en place si la position d'arrivée est invalide.
                    address::list_mut(site, &from)?.insert(from_index, node);
                    return Err(EditError::Index(*index));
                }
            };
            dest.insert(*index, node);
            // Le nœud appartient désormais au propriétaire d'arrivée (page, gabarit, composant).
            Ok(Command::Move {
                at: Target {
                    owner: to.owner.clone(),
                    node: at.node.clone(),
                },
                to: from,
                index: from_index,
            })
        }
        Command::SetLayoutProp { layout, key, value } => {
            let l = site
                .layouts
                .iter_mut()
                .find(|l| &l.id == layout)
                .ok_or_else(|| EditError::NotFound(format!("gabarit {layout}")))?;
            let old = match value {
                Some(v) => l.props.insert(key.clone(), v.clone()),
                None => l.props.remove(key),
            };
            Ok(Command::SetLayoutProp {
                layout: layout.clone(),
                key: key.clone(),
                value: old,
            })
        }
        Command::SetPageProp { page, key, value } => {
            let p = site
                .pages
                .iter_mut()
                .find(|p| &p.id == page)
                .ok_or_else(|| EditError::NotFound(format!("page {page}")))?;
            let old = match value {
                Some(v) => p.props.insert(key.clone(), v.clone()),
                None => p.props.remove(key),
            };
            Ok(Command::SetPageProp {
                page: page.clone(),
                key: key.clone(),
                value: old,
            })
        }
        Command::SetDecl {
            rule,
            prop,
            value,
            important,
        } => {
            let new = match value.as_deref() {
                Some(v) if v.trim().is_empty() => {
                    return Err(EditError::InvalidCss(format!("{prop}:")));
                }
                Some(v) => Some(crate::style::checked_decl(prop, v, *important)?),
                None => None,
            };
            let r = crate::style::rule_mut(site, rule)?;
            let pos = r.decls.iter().rposition(|d| &d.prop == prop);
            match (pos, new) {
                (Some(i), Some(d)) => {
                    let old = std::mem::replace(&mut r.decls[i], d);
                    Ok(Command::SetDecl {
                        rule: rule.clone(),
                        prop: prop.clone(),
                        value: Some(old.value),
                        important: old.important,
                    })
                }
                (Some(i), None) => Ok(Command::InsertDecl {
                    rule: rule.clone(),
                    index: i,
                    decl: r.decls.remove(i),
                }),
                (None, Some(d)) => {
                    r.decls.push(d);
                    Ok(Command::RemoveDeclAt {
                        rule: rule.clone(),
                        index: r.decls.len() - 1,
                    })
                }
                (None, None) => Err(EditError::NotFound(format!("propriété {prop}"))),
            }
        }
        Command::InsertDecl { rule, index, decl } => {
            let d = crate::style::checked_decl(&decl.prop, &decl.value, decl.important)?;
            let r = crate::style::rule_mut(site, rule)?;
            if *index > r.decls.len() {
                return Err(EditError::Index(*index));
            }
            r.decls.insert(*index, d);
            Ok(Command::RemoveDeclAt {
                rule: rule.clone(),
                index: *index,
            })
        }
        Command::RemoveDeclAt { rule, index } => {
            let r = crate::style::rule_mut(site, rule)?;
            if *index >= r.decls.len() {
                return Err(EditError::Index(*index));
            }
            Ok(Command::InsertDecl {
                rule: rule.clone(),
                index: *index,
                decl: r.decls.remove(*index),
            })
        }
        Command::SetSelector { rule, selector } => {
            let selector = crate::style::checked_selector(selector)?;
            let r = crate::style::rule_mut(site, rule)?;
            Ok(Command::SetSelector {
                rule: rule.clone(),
                selector: std::mem::replace(&mut r.selector, selector),
            })
        }
        Command::InsertStyle { index, item } => {
            let item = crate::style::checked_item(site, item)?;
            crate::style::insert_item(site, *index, item)?;
            Ok(Command::RemoveStyleAt { index: *index })
        }
        Command::RemoveStyleAt { index } => Ok(Command::InsertStyle {
            index: *index,
            item: crate::style::remove_item(site, *index)?,
        }),
        Command::RemoveRule { rule } => {
            let index = crate::style::rule_index(site, rule)?;
            apply(site, &Command::RemoveStyleAt { index })
        }
        Command::RenameClass { from, to } => {
            crate::classes::rename(site, from, to)?;
            Ok(Command::RenameClass {
                from: to.clone(),
                to: from.clone(),
            })
        }
        Command::RenameVariable { from, to } => {
            crate::variables::rename(site, from, to)?;
            Ok(Command::RenameVariable {
                from: to.trim_start_matches("--").to_string(),
                to: from.trim_start_matches("--").to_string(),
            })
        }
        Command::SetBound { .. }
        | Command::SetEntryField { .. }
        | Command::SetEntryBody { .. }
        | Command::CreateEntry { .. }
        | Command::WriteEntry { .. }
        | Command::ReplaceInEntry { .. }
        | Command::SetCmsField { .. }
        | Command::AddCmsField { .. }
        | Command::RemoveCmsField { .. }
        | Command::MoveCmsField { .. }
        | Command::SetCmsCollection { .. }
        | Command::CreateCmsCollection { .. }
        | Command::RemoveCmsCollection { .. }
        | Command::WriteCmsConfig { .. }
        | Command::SetDataValue { .. }
        | Command::MoveFiles { .. }
        | Command::WriteDataFile { .. } => Err(EditError::External),
        Command::ResizeBreakpoint { id, width } => {
            let bad = |m: &str| EditError::InvalidBreakpoints(m.to_string());
            let i = site
                .breakpoints
                .iter()
                .position(|b| b.id == *id)
                .ok_or_else(|| bad(id))?;
            let old = site.breakpoints[i].clone();
            let (old_w, is_max) = match (old.max_width, old.min_width) {
                (Some(w), _) => (w, true),
                (None, Some(w)) => (w, false),
                _ => return Err(bad(id)),
            };
            if *width == old_w {
                return Ok(cmd.clone());
            }
            // Points du même sens : la nouvelle largeur ne les franchit pas.
            let same_side = site
                .breakpoints
                .iter()
                .filter(|b| b.id != *id)
                .filter_map(|b| if is_max { b.max_width } else { b.min_width });
            let keeps_order = same_side
                .into_iter()
                .all(|w| w != *width && (w > old_w) == (w > *width));
            if !keeps_order || !(100..100_000).contains(width) {
                return Err(bad(id));
            }
            let old_media = old.media();
            let mut new = old;
            if is_max {
                new.max_width = Some(*width);
            } else {
                new.min_width = Some(*width);
            }
            let new_media = new.media();
            site.breakpoints[i] = new;
            if let Some(sheet) = site.stylesheet.as_mut() {
                for item in &mut sheet.items {
                    match item {
                        revel_model::StyleItem::Rule(r) if r.media == old_media => {
                            r.media = new_media.clone()
                        }
                        revel_model::StyleItem::Comment { media, .. } if *media == old_media => {
                            *media = new_media.clone()
                        }
                        _ => {}
                    }
                }
            }
            Ok(Command::ResizeBreakpoint {
                id: id.clone(),
                width: old_w,
            })
        }
        Command::AddPage { page, index } => {
            if site.pages.iter().any(|p| p.id == page.id) {
                return Err(EditError::DuplicateId(page.id.clone()));
            }
            check_page_path(site, &page.path, None)?;
            let used = site.node_ids();
            let mut fresh = Vec::new();
            walk(&page.body, &mut |n| {
                if let Some(id) = node_id(n) {
                    fresh.push(id.to_string());
                }
            });
            if let Some(id) = fresh.iter().find(|i| used.contains(*i)) {
                return Err(EditError::DuplicateId(id.clone()));
            }
            let i = index.unwrap_or(usize::MAX).min(site.pages.len());
            site.pages.insert(i, page.clone());
            Ok(Command::RemovePage {
                id: page.id.clone(),
            })
        }
        Command::RemovePage { id } => {
            let i = site
                .pages
                .iter()
                .position(|p| &p.id == id)
                .ok_or_else(|| EditError::NotFound(format!("page {id}")))?;
            let page = site.pages.remove(i);
            Ok(Command::AddPage {
                page,
                index: Some(i),
            })
        }
        Command::SetPagePath { id, path } => {
            check_page_path(site, path, Some(id))?;
            let p = site
                .pages
                .iter_mut()
                .find(|p| &p.id == id)
                .ok_or_else(|| EditError::NotFound(format!("page {id}")))?;
            Ok(Command::SetPagePath {
                id: id.clone(),
                path: std::mem::replace(&mut p.path, path.clone()),
            })
        }
        Command::SetPageDraft { id, draft } => {
            let p = site
                .pages
                .iter_mut()
                .find(|p| &p.id == id)
                .ok_or_else(|| EditError::NotFound(format!("page {id}")))?;
            Ok(Command::SetPageDraft {
                id: id.clone(),
                draft: std::mem::replace(&mut p.draft, *draft),
            })
        }
        Command::SetPageName { id, name } => {
            let p = site
                .pages
                .iter_mut()
                .find(|p| &p.id == id)
                .ok_or_else(|| EditError::NotFound(format!("page {id}")))?;
            let name = name
                .as_ref()
                .map(|n| n.trim().to_string())
                .filter(|n| !n.is_empty());
            Ok(Command::SetPageName {
                id: id.clone(),
                name: std::mem::replace(&mut p.name, name),
            })
        }
        Command::SetCollectionPages { id, path, layout } => {
            if let Some(p) = path
                && (!p.starts_with('/') || !p.contains("{{"))
            {
                return Err(EditError::InvalidPath(p.clone()));
            }
            if let Some(l) = layout
                && !site.layouts.iter().any(|x| &x.id == l)
            {
                return Err(EditError::NotFound(format!("gabarit {l}")));
            }
            let c = site
                .collections
                .iter_mut()
                .find(|c| &c.id == id)
                .ok_or_else(|| EditError::NotFound(format!("collection {id}")))?;
            Ok(Command::SetCollectionPages {
                id: id.clone(),
                path: std::mem::replace(&mut c.path, path.clone()),
                layout: std::mem::replace(&mut c.layout, layout.clone()),
            })
        }
        Command::SetCollectionDef { id, def } => {
            if let Some(p) = &def.path
                && (!p.starts_with('/') || !p.contains("{{"))
            {
                return Err(EditError::InvalidPath(p.clone()));
            }
            if let Some(l) = &def.layout
                && !site.layouts.iter().any(|x| &x.id == l)
            {
                return Err(EditError::NotFound(format!("gabarit {l}")));
            }
            let c = site
                .collections
                .iter_mut()
                .find(|c| &c.id == id)
                .ok_or_else(|| EditError::NotFound(format!("collection {id}")))?;
            let mut new = (**def).clone();
            new.id = id.clone();
            Ok(Command::SetCollectionDef {
                id: id.clone(),
                def: Box::new(std::mem::replace(c, new)),
            })
        }
        Command::SetRedirects { redirects } => {
            for r in redirects {
                if !r.from.starts_with('/') || r.from == r.to || r.to.trim().is_empty() {
                    return Err(EditError::InvalidRedirect(r.from.clone()));
                }
            }
            Ok(Command::SetRedirects {
                redirects: std::mem::replace(&mut site.redirects, redirects.clone()),
            })
        }
        Command::SetSeoSettings { seo } => Ok(Command::SetSeoSettings {
            seo: Box::new(std::mem::replace(&mut site.settings.seo, (**seo).clone())),
        }),
        Command::SetPageTransition { transition } => {
            if transition
                .as_deref()
                .is_some_and(|t| !PAGE_TRANSITIONS.contains(&t))
            {
                return Err(EditError::WrongKind(transition.clone().unwrap_or_default()));
            }
            Ok(Command::SetPageTransition {
                transition: std::mem::replace(
                    &mut site.settings.page_transition,
                    transition.clone(),
                ),
            })
        }
        Command::SetDefaultScheme { scheme } => {
            // Thème ajouté (D-207) : un des thèmes du site.
            let custom = scheme
                .as_deref()
                .is_some_and(|s| site.settings.themes.iter().any(|t| t.id == s));
            if !custom && !matches!(scheme.as_deref(), None | Some("dark") | Some("light")) {
                return Err(EditError::WrongKind(scheme.clone().unwrap_or_default()));
            }
            Ok(Command::SetDefaultScheme {
                scheme: std::mem::replace(&mut site.settings.default_scheme, scheme.clone()),
            })
        }
        Command::SetSmoothScroll { on } => Ok(Command::SetSmoothScroll {
            on: std::mem::replace(&mut site.settings.smooth_scroll, *on),
        }),
        Command::SetFeeds { feeds } => {
            for f in feeds {
                if !f.path.starts_with('/')
                    || !f.path.ends_with(".xml")
                    || !site.collections.iter().any(|c| c.id == f.collection)
                {
                    return Err(EditError::WrongKind(f.path.clone()));
                }
            }
            Ok(Command::SetFeeds {
                feeds: std::mem::replace(&mut site.settings.feeds, feeds.clone()),
            })
        }
        Command::SetFeedSources { sources } => {
            for f in sources {
                let ok = (f.url.starts_with("https://") || f.url.starts_with("http://"))
                    && site.collections.iter().any(|c| c.id == f.collection);
                if !ok {
                    return Err(EditError::WrongKind(f.url.clone()));
                }
            }
            Ok(Command::SetFeedSources {
                sources: std::mem::replace(&mut site.settings.feed_sources, sources.clone()),
            })
        }
        Command::SetTextStyles { styles } => Ok(Command::SetTextStyles {
            styles: std::mem::replace(&mut site.settings.text_styles, styles.clone()),
        }),
        Command::SetThemes { themes } => Ok(Command::SetThemes {
            themes: std::mem::replace(&mut site.settings.themes, themes.clone()),
        }),
        Command::SetFormSettings { forms } => {
            let mut forms = forms.clone();
            forms.recipient = forms.recipient.trim().to_string();
            forms.route_field = forms.route_field.trim().to_string();
            for r in &mut forms.routes {
                r.value = r.value.trim().to_string();
                r.recipient = r.recipient.trim().to_string();
            }
            Ok(Command::SetFormSettings {
                forms: std::mem::replace(&mut site.settings.forms, forms),
            })
        }
        Command::SetGlobal { path, value } => set_global(site, path, value.as_ref()),
        Command::SetSiteLabel { path, label } => {
            let label = label
                .as_deref()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_string);
            let old = match label {
                Some(l) => site.settings.site_labels.insert(path.clone(), l),
                None => site.settings.site_labels.remove(path),
            };
            Ok(Command::SetSiteLabel {
                path: path.clone(),
                label: old,
            })
        }
        Command::SetSiteInfo {
            name,
            base_url,
            default_locale,
            typography,
        } => {
            let name = name.trim();
            if name.is_empty() {
                return Err(EditError::InvalidSite("name".into()));
            }
            let url = match base_url.as_deref().map(str::trim).filter(|u| !u.is_empty()) {
                None => None,
                Some(u) => Some(clean_url(u).ok_or_else(|| EditError::InvalidSite(u.to_string()))?),
            };
            let code = default_locale.trim();
            if !code.eq_ignore_ascii_case(&site.default_locale)
                && (!revel_model::valid_locale_code(code)
                    || site
                        .locales
                        .iter()
                        .any(|l| l.code.eq_ignore_ascii_case(code)))
            {
                return Err(EditError::InvalidLocale(code.to_string()));
            }
            let typo = typography
                .as_deref()
                .filter(|t| *t == "fr")
                .map(str::to_string);
            Ok(Command::SetSiteInfo {
                name: std::mem::replace(&mut site.name, name.to_string()),
                base_url: std::mem::replace(&mut site.base_url, url),
                default_locale: std::mem::replace(&mut site.default_locale, code.to_string()),
                typography: std::mem::replace(&mut site.settings.typography, typo),
            })
        }
        Command::SetFilter { name, filter } => {
            let old = match filter {
                Some(f) => site.settings.filters.insert(name.clone(), f.clone()),
                None => site.settings.filters.remove(name),
            };
            Ok(Command::SetFilter {
                name: name.clone(),
                filter: old,
            })
        }
        Command::SetCode { page, code } => {
            let clean = revel_model::CustomCode {
                head: code.head.trim_end().to_string(),
                body: code.body.trim_end().to_string(),
            };
            let slot = match page {
                None => &mut site.settings.code,
                Some(id) => {
                    &mut site
                        .pages
                        .iter_mut()
                        .find(|p| p.id == *id)
                        .ok_or_else(|| EditError::NotFound(id.clone()))?
                        .code
                }
            };
            Ok(Command::SetCode {
                page: page.clone(),
                code: std::mem::replace(slot, clean),
            })
        }
        Command::AddLayout { layout, index } => {
            if site.layouts.iter().any(|l| l.id == layout.id) {
                return Err(EditError::DuplicateId(layout.id.clone()));
            }
            let used = site.node_ids();
            let mut fresh = Vec::new();
            walk(&layout.body, &mut |n| {
                if let Some(id) = node_id(n) {
                    fresh.push(id.to_string());
                }
            });
            if let Some(id) = fresh.iter().find(|i| used.contains(*i)) {
                return Err(EditError::DuplicateId(id.clone()));
            }
            let i = index.unwrap_or(usize::MAX).min(site.layouts.len());
            site.layouts.insert(i, layout.clone());
            Ok(Command::RemoveLayout {
                id: layout.id.clone(),
            })
        }
        Command::RemoveLayout { id } => {
            let i = site
                .layouts
                .iter()
                .position(|l| &l.id == id)
                .ok_or_else(|| EditError::NotFound(id.clone()))?;
            let used = site.layouts.iter().any(|l| l.parent.as_deref() == Some(id))
                || site.pages.iter().any(|p| p.layout.as_deref() == Some(id))
                || site
                    .collections
                    .iter()
                    .any(|c| c.layout.as_deref() == Some(id));
            if used {
                return Err(EditError::WrongKind(id.clone()));
            }
            let layout = site.layouts.remove(i);
            Ok(Command::AddLayout {
                layout,
                index: Some(i),
            })
        }
        Command::AddLocale { locale, index } => {
            crate::locale::check_new_locale(site, &locale.code)?;
            let i = index.unwrap_or(site.locales.len()).min(site.locales.len());
            site.locales.insert(i, locale.clone());
            Ok(Command::RemoveLocale {
                code: locale.code.clone(),
            })
        }
        Command::RemoveLocale { code } => {
            let i = site
                .locales
                .iter()
                .position(|l| l.code == *code)
                .ok_or_else(|| EditError::InvalidLocale(code.clone()))?;
            let locale = site.locales.remove(i);
            Ok(Command::AddLocale {
                locale,
                index: Some(i),
            })
        }
        Command::SetLocale { code, name, draft } => {
            let l = site
                .locales
                .iter_mut()
                .find(|l| l.code == *code)
                .ok_or_else(|| EditError::InvalidLocale(code.clone()))?;
            let name = name
                .as_deref()
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map(str::to_string);
            Ok(Command::SetLocale {
                code: code.clone(),
                name: std::mem::replace(&mut l.name, name),
                draft: std::mem::replace(&mut l.draft, *draft),
            })
        }
        Command::SetTranslation {
            locale,
            source,
            text,
            machine,
        } => {
            let l = site
                .locales
                .iter_mut()
                .find(|l| l.code == *locale)
                .ok_or_else(|| EditError::InvalidLocale(locale.clone()))?;
            let key = crate::locale::normalize(source);
            if key.is_empty() {
                return Err(EditError::Bound(source.clone()));
            }
            let text = text
                .as_deref()
                .map(crate::locale::normalize)
                .filter(|t| !t.is_empty());
            let mark = crate::locale::text_key(&key);
            let was_machine = if *machine && text.is_some() {
                !l.machine.insert(mark)
            } else {
                l.machine.remove(&mark)
            };
            let old = match text {
                Some(t) => l.texts.insert(key.clone(), t),
                None => l.texts.remove(&key),
            };
            Ok(Command::SetTranslation {
                locale: locale.clone(),
                source: key,
                machine: was_machine && old.is_some(),
                text: old,
            })
        }
        Command::MarkMachine { locale, keys, on } => {
            let l = site
                .locales
                .iter_mut()
                .find(|l| l.code == *locale)
                .ok_or_else(|| EditError::InvalidLocale(locale.clone()))?;
            // Seules les marques changées sont rétablies à l'annulation.
            let changed: Vec<String> = keys
                .iter()
                .filter(|k| {
                    if *on {
                        l.machine.insert((*k).clone())
                    } else {
                        l.machine.remove(*k)
                    }
                })
                .cloned()
                .collect();
            Ok(Command::MarkMachine {
                locale: locale.clone(),
                keys: changed,
                on: !on,
            })
        }
        Command::MarkKept { locale, keys, on } => {
            let l = site
                .locales
                .iter_mut()
                .find(|l| l.code == *locale)
                .ok_or_else(|| EditError::InvalidLocale(locale.clone()))?;
            let changed: Vec<String> = keys
                .iter()
                .filter(|k| {
                    if *on {
                        l.kept.insert((*k).clone())
                    } else {
                        l.kept.remove(*k)
                    }
                })
                .cloned()
                .collect();
            Ok(Command::MarkKept {
                locale: locale.clone(),
                keys: changed,
                on: !on,
            })
        }
        Command::SetNoTranslate { terms } => {
            let clean: Vec<String> = terms
                .iter()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .fold(Vec::new(), |mut v, t| {
                    if !v.contains(&t) {
                        v.push(t);
                    }
                    v
                });
            Ok(Command::SetNoTranslate {
                terms: std::mem::replace(&mut site.settings.no_translate, clean),
            })
        }
        Command::SetMediaAlt { url, alt } => {
            let old = match alt.as_ref().map(|a| a.trim()).filter(|a| !a.is_empty()) {
                Some(a) => site.library.alt.insert(url.clone(), a.to_string()),
                None => site.library.alt.remove(url),
            };
            Ok(Command::SetMediaAlt {
                url: url.clone(),
                alt: old,
            })
        }
        Command::SetMediaNative { url, native } => {
            let was = if *native {
                !site.library.native.insert(url.clone())
            } else {
                site.library.native.remove(url)
            };
            Ok(Command::SetMediaNative {
                url: url.clone(),
                native: was,
            })
        }
        Command::SetShelf { kind, shelf } => {
            let slot = match kind {
                ShelfKind::Media => &mut site.library.media,
                ShelfKind::Components => &mut site.library.components,
                ShelfKind::Pages => &mut site.library.pages,
            };
            Ok(Command::SetShelf {
                kind: *kind,
                shelf: std::mem::replace(slot, shelf.clone()),
            })
        }
        Command::SetMapPositions { positions } => {
            let mut old = BTreeMap::new();
            for (key, pos) in positions {
                let before = match pos {
                    Some(p) => site.library.map.insert(key.clone(), *p),
                    None => site.library.map.remove(key),
                };
                old.insert(key.clone(), before);
            }
            Ok(Command::SetMapPositions { positions: old })
        }
        Command::SetBreakpoints { breakpoints } => {
            check_breakpoints(breakpoints)?;
            Ok(Command::SetBreakpoints {
                breakpoints: std::mem::replace(&mut site.breakpoints, breakpoints.clone()),
            })
        }
        Command::AddComponent { component, index } => {
            if site.components.iter().any(|c| c.id == component.id) {
                return Err(EditError::DuplicateId(component.id.clone()));
            }
            let used = site.node_ids();
            let mut seen = std::collections::HashSet::new();
            let mut dup = None;
            walk(&component.body, &mut |n| {
                if let Some(id) = node_id(n)
                    && (used.contains(id) || !seen.insert(id.to_string()))
                {
                    dup.get_or_insert_with(|| id.to_string());
                }
            });
            if let Some(id) = dup {
                return Err(EditError::DuplicateId(id));
            }
            check_props(&component.props)?;
            let i = index.unwrap_or(usize::MAX).min(site.components.len());
            site.components.insert(i, component.clone());
            Ok(Command::RemoveComponent {
                id: component.id.clone(),
            })
        }
        Command::RemoveComponent { id } => {
            let i = site
                .components
                .iter()
                .position(|c| &c.id == id)
                .ok_or_else(|| EditError::NotFound(id.clone()))?;
            if crate::make::uses_of(site, id) > 0 {
                return Err(EditError::InUse(id.clone()));
            }
            let component = site.components.remove(i);
            Ok(Command::AddComponent {
                component,
                index: Some(i),
            })
        }
        Command::SetComponentName { id, name } => {
            let c = site
                .components
                .iter_mut()
                .find(|c| &c.id == id)
                .ok_or_else(|| EditError::NotFound(id.clone()))?;
            let name = name
                .as_ref()
                .map(|n| n.trim().to_string())
                .filter(|n| !n.is_empty());
            Ok(Command::SetComponentName {
                id: id.clone(),
                name: std::mem::replace(&mut c.name, name),
            })
        }
        Command::SetComponentLabel { id, from } => {
            let c = site
                .components
                .iter_mut()
                .find(|c| &c.id == id)
                .ok_or_else(|| EditError::NotFound(id.clone()))?;
            Ok(Command::SetComponentLabel {
                id: id.clone(),
                from: std::mem::replace(&mut c.label_from, from.clone()),
            })
        }
        Command::SetLayoutBody { id, body } => {
            let i = site
                .layouts
                .iter()
                .position(|l| &l.id == id)
                .ok_or_else(|| EditError::NotFound(format!("gabarit {id}")))?;
            let mut old_ids = std::collections::HashSet::new();
            walk(&site.layouts[i].body, &mut |n| {
                if let Some(x) = node_id(n) {
                    old_ids.insert(x.to_string());
                }
            });
            let taken = site.node_ids();
            let mut dup = None;
            walk(body, &mut |n| {
                if let Some(x) = node_id(n)
                    && !old_ids.contains(x)
                    && taken.contains(x)
                {
                    dup.get_or_insert_with(|| x.to_string());
                }
            });
            if let Some(x) = dup {
                return Err(EditError::DuplicateId(x));
            }
            Ok(Command::SetLayoutBody {
                id: id.clone(),
                body: std::mem::replace(&mut site.layouts[i].body, body.clone()),
            })
        }
        Command::SetComponentBody { id, body } => {
            let i = site
                .components
                .iter()
                .position(|c| &c.id == id)
                .ok_or_else(|| EditError::NotFound(id.clone()))?;
            // Identifiants nouveaux du contenu : pas déjà pris ailleurs dans le site.
            let old_ids: std::collections::HashSet<String> = {
                let mut v = std::collections::HashSet::new();
                walk(&site.components[i].body, &mut |n| {
                    if let Some(x) = node_id(n) {
                        v.insert(x.to_string());
                    }
                });
                v
            };
            let taken = site.node_ids();
            let mut dup = None;
            walk(body, &mut |n| {
                if let Some(x) = node_id(n)
                    && !old_ids.contains(x)
                    && taken.contains(x)
                {
                    dup.get_or_insert_with(|| x.to_string());
                }
            });
            if let Some(x) = dup {
                return Err(EditError::DuplicateId(x));
            }
            Ok(Command::SetComponentBody {
                id: id.clone(),
                body: std::mem::replace(&mut site.components[i].body, body.clone()),
            })
        }
        Command::SetComponentProps { id, props } => {
            check_props(props)?;
            let c = site
                .components
                .iter_mut()
                .find(|c| &c.id == id)
                .ok_or_else(|| EditError::NotFound(id.clone()))?;
            Ok(Command::SetComponentProps {
                id: id.clone(),
                props: std::mem::replace(&mut c.props, props.clone()),
            })
        }
        Command::SetLayoutFields { id, fields } => {
            check_props(fields)?;
            let l = site
                .layouts
                .iter_mut()
                .find(|l| &l.id == id)
                .ok_or_else(|| EditError::NotFound(format!("gabarit {id}")))?;
            Ok(Command::SetLayoutFields {
                id: id.clone(),
                fields: std::mem::replace(&mut l.fields, fields.clone()),
            })
        }
        Command::SetComponentVariants { id, variants } => {
            for v in variants {
                if !revel_model::valid_variant_id(&v.id) {
                    return Err(EditError::NotFound(format!("variante {}", v.id)));
                }
            }
            let c = site
                .components
                .iter_mut()
                .find(|c| &c.id == id)
                .ok_or_else(|| EditError::NotFound(format!("composant {id}")))?;
            Ok(Command::SetComponentVariants {
                id: id.clone(),
                variants: std::mem::replace(&mut c.variants, variants.clone()),
            })
        }
        Command::SetUseVariant { at, variant } => match address::node_mut(site, at)? {
            Node::Use { variant: v, .. } => Ok(Command::SetUseVariant {
                at: at.clone(),
                variant: std::mem::replace(v, variant.clone()),
            }),
            _ => Err(EditError::WrongKind(at.node.clone())),
        },
        Command::SetUseArg { at, name, value } => match address::node_mut(site, at)? {
            Node::Use { args, .. } => {
                let old = match value {
                    Some(v) => args.insert(name.clone(), v.clone()),
                    None => args.remove(name),
                };
                Ok(Command::SetUseArg {
                    at: at.clone(),
                    name: name.clone(),
                    value: old,
                })
            }
            _ => Err(EditError::WrongKind(at.node.clone())),
        },
        Command::Duplicate { .. }
        | Command::Wrap { .. }
        | Command::InsertPreset { .. }
        | Command::ConvertPreset { .. }
        | Command::MakeComponent { .. }
        | Command::Detach { .. }
        | Command::Translate { .. }
        | Command::AddRule { .. } => {
            let concrete = expand(site, cmd)?;
            apply(site, &concrete)
        }
        Command::Batch { commands } => {
            let mut inverses: Vec<Command> = Vec::with_capacity(commands.len());
            for c in commands {
                match apply(site, c) {
                    Ok(inv) => inverses.push(inv),
                    Err(e) => {
                        // Annulation de ce qui a déjà été appliqué : la suite est atomique.
                        for inv in inverses.iter().rev() {
                            let _ = apply(site, inv);
                        }
                        return Err(e);
                    }
                }
            }
            inverses.reverse();
            Ok(Command::Batch { commands: inverses })
        }
    }
}

/// Points de rupture valides : la base `desktop` (sans largeur) en premier, identifiants uniques,
/// une seule largeur par point, largeurs strictement positives et toutes différentes.
fn check_breakpoints(bps: &[Breakpoint]) -> Result<(), EditError> {
    let bad = |m: &str| EditError::InvalidBreakpoints(m.to_string());
    match bps.first() {
        Some(b) if b.id == "desktop" && b.max_width.is_none() && b.min_width.is_none() => {}
        _ => return Err(bad("desktop")),
    }
    let mut ids = std::collections::HashSet::new();
    let mut widths = std::collections::HashSet::new();
    for b in bps {
        if b.id.is_empty() || !ids.insert(b.id.as_str()) {
            return Err(bad(&b.id));
        }
        if b.id == "desktop" {
            continue;
        }
        match (b.max_width, b.min_width) {
            (Some(w), None) | (None, Some(w)) if w > 0 && w < 100_000 => {
                if !widths.insert((b.max_width.is_some(), w)) {
                    return Err(bad(&b.id));
                }
            }
            _ => return Err(bad(&b.id)),
        }
    }
    Ok(())
}

/// Nom de balise HTML acceptable (lettres, chiffres, tirets ; commence par une lettre).
fn valid_tag(t: &str) -> bool {
    let mut c = t.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic())
        && c.all(|x| x.is_ascii_alphanumeric() || x == '-')
}

impl Command {
    /// Nœud principal visé (pour la sélection après une commande).
    pub fn target(&self) -> Option<&Target> {
        match self {
            Self::SetAttr { at, .. }
            | Self::RemoveAttr { at, .. }
            | Self::InsertAttr { at, .. }
            | Self::RemoveAttrAt { at, .. }
            | Self::SetTag { at, .. }
            | Self::SetImage { at, .. }
            | Self::SetLogic { at, .. }
            | Self::Remove { at }
            | Self::Move { at, .. }
            | Self::Duplicate { at }
            | Self::Wrap { at, .. } => Some(at),
            Self::Batch { commands } => commands.iter().find_map(Self::target),
            _ => None,
        }
    }

    /// Deux commandes successives peuvent-elles être fusionnées dans l'historique (saisie continue
    /// dans un champ) ? Même genre et même cible.
    pub fn same_field(&self, other: &Command) -> bool {
        match (self, other) {
            (Self::SetAttr { at: a, name: n, .. }, Self::SetAttr { at: b, name: m, .. }) => {
                a == b && n == m
            }
            (
                Self::SetText {
                    parent: a,
                    index: i,
                    ..
                },
                Self::SetText {
                    parent: b,
                    index: j,
                    ..
                },
            ) => a == b && i == j,
            (
                Self::SetPageProp {
                    page: a, key: k, ..
                },
                Self::SetPageProp {
                    page: b, key: l, ..
                },
            ) => a == b && k == l,
            (Self::SetLogic { at: a, .. }, Self::SetLogic { at: b, .. }) => a == b,
            (
                Self::SetDecl {
                    rule: a, prop: p, ..
                },
                Self::SetDecl {
                    rule: b, prop: q, ..
                },
            ) => a == b && p == q,
            (Self::SetSelector { rule: a, .. }, Self::SetSelector { rule: b, .. }) => a == b,
            (Self::SetBound { binding: a, .. }, Self::SetBound { binding: b, .. }) => a == b,
            (Self::SetUseArg { at: a, name: m, .. }, Self::SetUseArg { at: b, name: n, .. }) => {
                a == b && m == n
            }
            (
                Self::SetEntryBody {
                    folder: a, file: f, ..
                },
                Self::SetEntryBody {
                    folder: b, file: g, ..
                },
            ) => a == b && f == g,
            _ => false,
        }
    }
}

/// Adresse publique d'un site : `http(s)://hôte[/chemin]`, sans `/` final.
pub fn clean_url(u: &str) -> Option<String> {
    let u = u.trim().trim_end_matches('/');
    let rest = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"))?;
    let host = rest.split('/').next().unwrap_or_default();
    let ok = !host.is_empty()
        && !rest.contains(char::is_whitespace)
        && host
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'));
    ok.then(|| u.to_string())
}

/// Valeur des données globales du document à un chemin de clés.
pub fn global_at<'a>(site: &'a Site, path: &[String]) -> Option<&'a Value> {
    let (first, rest) = path.split_first()?;
    let mut cur = site.data.get(first)?;
    for k in rest {
        cur = cur.get(k)?;
    }
    Some(cur)
}

/// Écrit une valeur des données globales du document (voir `Command::SetGlobal`).
fn set_global(
    site: &mut Site,
    path: &[String],
    value: Option<&Value>,
) -> Result<Command, EditError> {
    let bad = || EditError::InvalidPath(path.join("."));
    if path.is_empty()
        || path
            .iter()
            .any(|k| k.trim().is_empty() || k.contains('.') || k.trim() != k)
    {
        return Err(bad());
    }
    // Plus court début du chemin absent : ce que l'inverse retire.
    let missing = (1..=path.len()).find(|n| global_at(site, &path[..*n]).is_none());
    let old = global_at(site, path).cloned();
    match value {
        None => {
            if old.is_none() {
                return Ok(Command::SetGlobal {
                    path: path.to_vec(),
                    value: None,
                });
            }
            let (last, parents) = path.split_last().ok_or_else(bad)?;
            if parents.is_empty() {
                site.data.remove(last);
            } else {
                let mut cur = site.data.get_mut(&parents[0]).ok_or_else(bad)?;
                for k in &parents[1..] {
                    cur = cur.get_mut(k).ok_or_else(bad)?;
                }
                cur.as_object_mut().ok_or_else(bad)?.remove(last);
            }
            Ok(Command::SetGlobal {
                path: path.to_vec(),
                value: old,
            })
        }
        Some(v) => {
            let (first, rest) = path.split_first().ok_or_else(bad)?;
            if rest.is_empty() {
                site.data.insert(first.clone(), v.clone());
            } else {
                let mut cur = site
                    .data
                    .entry(first.clone())
                    .or_insert_with(|| Value::Object(Default::default()));
                for (i, k) in rest.iter().enumerate() {
                    let obj = cur.as_object_mut().ok_or_else(bad)?;
                    if i + 1 == rest.len() {
                        obj.insert(k.clone(), v.clone());
                        break;
                    }
                    cur = obj
                        .entry(k.clone())
                        .or_insert_with(|| Value::Object(Default::default()));
                }
            }
            Ok(match missing {
                Some(n) => Command::SetGlobal {
                    path: path[..n].to_vec(),
                    value: None,
                },
                None => Command::SetGlobal {
                    path: path.to_vec(),
                    value: old,
                },
            })
        }
    }
}
