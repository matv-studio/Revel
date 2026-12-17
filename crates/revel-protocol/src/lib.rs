//! `revel-protocol` : messages échangés entre l'interface (WebAssembly) et le cœur de Revel.
//!
//! Types sérialisables uniquement, sans dépendance système : la même crate est compilée
//! pour l'interface (wasm32) et pour l'application, la ligne de commande et le futur serveur MCP.

pub mod hosting;

use serde::{Deserialize, Serialize};

/// Site connu de l'application.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentSite {
    pub path: String,
    pub name: String,
    /// Date d'ouverture (RFC 3339).
    pub opened_at: String,
    /// Vignette du site dans l'accueil : couleur choisie (`#rrggbb`) ; `None` : teinte tirée de
    /// son nom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Vignette : image de la page d'accueil (prise dans le canevas, gardée par l'application).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub homepage: bool,
    /// Image de la page d'accueil (adresse `data:`), jointe à la lecture de la liste.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Image absente ou antérieure à la dernière modification du site : à reprendre.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub image_stale: bool,
    /// Vignette choisie dans la boîte « Vignette » ; sinon image de la page d'accueil, reprise à
    /// chaque publication et synchronisation (D-222).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chosen: bool,
    /// Dernière publication ou synchronisation (secondes depuis 1970) : image plus ancienne
    /// reprise (D-222).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<u64>,
}

/// Site Revel d'un dépôt GitHub du compte connecté (dépôt avec `site.revel.json` à la racine),
/// avec sa copie sur cet ordinateur s'il y en a une (D-127).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubSite {
    /// `proprietaire/nom`.
    pub repo: String,
    pub name: String,
    pub private: bool,
    pub clone_url: String,
    pub html_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Dernier envoi sur GitHub (RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pushed_at: Option<String>,
    /// Taille du dépôt en Kio (indication avant le téléchargement).
    #[serde(default)]
    pub size_kb: u64,
    /// Dossier du site sur cet ordinateur ; `None` : pas encore téléchargé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// Mise à jour des sites GitHub présents sur cet ordinateur (D-127).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubSyncReport {
    /// Sites qui ont reçu des versions.
    pub updated: Vec<String>,
    /// Sites dont les versions enregistrées ont été envoyées.
    pub sent: Vec<String>,
    /// Sites laissés de côté : versions faites des deux côtés avec des changements en cours, ou
    /// même endroit modifié des deux côtés (à vérifier en ouvrant le site).
    pub waiting: Vec<String>,
    /// Sites en échec (nom, message).
    pub failed: Vec<(String, String)>,
}

/// Bibliothèque d'icônes en ligne (D-205) : dépôt GitHub public et dossier de ses fichiers SVG.
/// La liste des noms est lue une fois puis gardée ; chaque dessin est lu à l'affichage ; une icône
/// choisie est copiée dans le site.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconLibrary {
    /// Nom montré (« Lucide »).
    pub name: String,
    /// Dépôt `propriétaire/nom`.
    pub repo: String,
    /// Dossier des fichiers SVG dans le dépôt (vide : racine).
    #[serde(default)]
    pub dir: String,
    /// Licence (identifiant SPDX, lu sur le dépôt).
    #[serde(default)]
    pub license: String,
}

impl IconLibrary {
    fn new(name: &str, repo: &str, dir: &str, license: &str) -> Self {
        Self {
            name: name.into(),
            repo: repo.into(),
            dir: dir.into(),
            license: license.into(),
        }
    }

    /// Clé stable de la bibliothèque (`dépôt/dossier`), aussi préfixe du nom des icônes choisies.
    pub fn key(&self) -> String {
        format!("{}/{}", self.repo, self.dir.trim_matches('/'))
            .trim_end_matches('/')
            .to_string()
    }
}

/// Bibliothèques proposées (licences vérifiées le 24/11/2026 : Lucide ISC, les autres MIT ; Remix
/// Icon écartée, licence au statut incertain). Lucide est active au départ.
pub fn suggested_icon_libraries() -> Vec<IconLibrary> {
    vec![
        IconLibrary::new("Lucide", "lucide-icons/lucide", "icons", "ISC"),
        IconLibrary::new("Tabler", "tabler/tabler-icons", "icons/outline", "MIT"),
        IconLibrary::new("Phosphor", "phosphor-icons/core", "assets/regular", "MIT"),
        IconLibrary::new(
            "Heroicons",
            "tailwindlabs/heroicons",
            "optimized/24/outline",
            "MIT",
        ),
        IconLibrary::new("Feather", "feathericons/feather", "icons", "MIT"),
    ]
}

/// Licence connue d'une bibliothèque d'icônes courante (identifiant SPDX, vérifiée le
/// 10/12/2026) : montrée dès l'ajout, même sans connexion ; celle lue sur le dépôt l'emporte.
pub fn known_icon_license(repo: &str) -> Option<&'static str> {
    const KNOWN: &[(&str, &str)] = &[
        ("lucide-icons/lucide", "ISC"),
        ("tabler/tabler-icons", "MIT"),
        ("phosphor-icons/core", "MIT"),
        ("tailwindlabs/heroicons", "MIT"),
        ("feathericons/feather", "MIT"),
        ("ionic-team/ionicons", "MIT"),
        ("primer/octicons", "MIT"),
        ("iconoir-icons/iconoir", "MIT"),
        ("twbs/icons", "MIT"),
        ("radix-ui/icons", "MIT"),
        ("simple-icons/simple-icons", "CC0-1.0"),
        ("google/material-design-icons", "Apache-2.0"),
        ("templarian/materialdesign", "Apache-2.0"),
    ];
    let r = repo.trim().trim_matches('/').to_ascii_lowercase();
    KNOWN.iter().find(|(k, _)| *k == r).map(|(_, l)| *l)
}

fn default_icon_libraries() -> Vec<IconLibrary> {
    suggested_icon_libraries().into_iter().take(1).collect()
}

/// Source d'un import de pages ou de composants (D-206).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ImportSource {
    /// Autre site Revel (dossier).
    Site { path: String },
    /// Fichiers HTML ou dossiers ; `components` : chaque fichier devient un composant (son
    /// `<body>`), sinon une page.
    Html {
        paths: Vec<String>,
        #[serde(default)]
        components: bool,
    },
    /// Fichier de composants (`.revel-component`).
    Component { path: String },
}

/// Page ou composant proposé à l'import.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportItem {
    /// Identifiant dans la source.
    pub id: String,
    pub name: String,
    /// Page : adresse dans la source ; composant : nombre de propriétés.
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub props: usize,
    /// Fichier HTML d'origine (import de fichiers HTML).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Collection : nombre de contenus (D-218).
    #[serde(default, skip_serializing_if = "is_zero_usize")]
    pub entries: usize,
}

/// Contenu d'une source d'import.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportList {
    /// Nom de la source (site, fichier).
    pub name: String,
    pub pages: Vec<ImportItem>,
    pub components: Vec<ImportItem>,
    /// Collections du CMS (site Revel) : libellé, adresse de leurs pages, nombre de contenus.
    #[serde(default)]
    pub collections: Vec<ImportItem>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Choix d'un import.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportChoice {
    #[serde(default)]
    pub pages: Vec<String>,
    #[serde(default)]
    pub components: Vec<String>,
    /// Composants utilisés apportés (sinon remplacés par leur contenu).
    #[serde(default)]
    pub uses: bool,
    /// Styles des classes, variables, animations, polices.
    #[serde(default)]
    pub styles: bool,
    /// Fichiers des médias copiés.
    #[serde(default)]
    pub media: bool,
    /// Collections du CMS choisies (avec `uses`, celles que lisent les pages viennent aussi),
    /// avec leurs contenus et le gabarit de leurs pages (D-218).
    #[serde(default)]
    pub collections: Vec<String>,
}

/// Bilan d'un import (prévu, ou fait).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportPlan {
    /// Pages ajoutées : identifiant dans la source → adresse dans le site ouvert.
    pub pages: Vec<(String, String)>,
    /// Composants ajoutés (identifiants dans le site ouvert).
    pub components: Vec<String>,
    /// Composants identiques déjà présents, réutilisés.
    pub reused: usize,
    /// Règles et blocs de style ajoutés.
    pub styles: usize,
    /// Variables ajoutées.
    pub vars: usize,
    /// Fichiers de médias copiés.
    pub media: usize,
    /// Classes renommées (avant, après).
    pub renamed: Vec<(String, String)>,
    /// Collections ajoutées : identifiant dans la source → identifiant dans le site ouvert.
    #[serde(default)]
    pub collections: Vec<(String, String)>,
    /// Contenus copiés avec elles.
    #[serde(default)]
    pub entries: usize,
    /// Gabarits ajoutés.
    #[serde(default)]
    pub layouts: usize,
}

/// Noms des icônes d'une bibliothèque (D-205), gardés sur l'ordinateur.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconIndex {
    /// Noms (fichier sans `.svg`), triés.
    pub names: Vec<String>,
    /// Licence lue sur le dépôt (SPDX), vide si inconnue.
    #[serde(default)]
    pub license: String,
    /// Lecture en ligne (secondes depuis 1970).
    #[serde(default)]
    pub fetched: u64,
    /// Liste gardée rendue faute de connexion.
    #[serde(default)]
    pub offline: bool,
}

/// Dessin d'une icône prêt à copier dans le site (D-205).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconDrawing {
    pub name: String,
    pub view_box: String,
    /// Contenu du `<svg>`, nettoyé (sans script ni gestionnaire d'événement).
    pub inner: String,
    /// Peinture posée sur le `<svg>` d'origine (`fill`, `stroke`, `stroke-width`…).
    #[serde(default)]
    pub paint: Vec<(String, String)>,
}

/// Modèle proposé à la création d'un site (D-128) : site prêt à adapter, inclus dans Revel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TemplateInfo {
    pub id: String,
    pub name: String,
    /// Catégorie de la galerie (`business`, `creative`, `commerce`…).
    pub category: String,
    pub description: String,
    /// Photo de la vignette (adresse en ligne) ; aucune : couleurs seules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
    /// Couleurs principales (fond, texte, accent…).
    #[serde(default)]
    pub palette: Vec<String>,
    /// Outils de Revel montrés par le modèle (identifiants : `cms`, `shop`, `form`…).
    #[serde(default)]
    pub features: Vec<String>,
    /// Nombre de pages.
    pub pages: usize,
    /// Modèle partagé (D-132) : auteur, licence, langue du contenu, taille (octets) ; vides
    /// pour les modèles inclus.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub license: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lang: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub size: u64,
    /// Images remplacées par des images d'attente en ligne (fichier de modèle léger).
    #[serde(default, skip_serializing_if = "is_zero_usize")]
    pub placeholders: usize,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

fn is_zero_usize(n: &usize) -> bool {
    *n == 0
}

/// Modèle à partager (D-132) : description donnée à l'enregistrement d'un site comme modèle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TemplateShare {
    /// Identifiant (lettres, chiffres, tirets) ; vide : tiré du nom.
    #[serde(default)]
    pub id: String,
    pub name: String,
    /// Catégorie de la galerie (`business`, `creative`…).
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    /// Licence du modèle (`CC-BY-4.0`, `CC0-1.0`, `MIT`…).
    #[serde(default)]
    pub license: String,
    /// Image de la vignette : chemin d'une image du site (`media/…`) ; aucune : couleurs seules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
}

/// Fichier de modèle enregistré (D-132).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateSaved {
    pub path: String,
    pub size: u64,
    /// Images remplacées par une image d'attente en ligne.
    pub placeholders: usize,
    /// Vidéos, sons et documents retirés (leurs adresses vidées).
    pub missing: usize,
    /// Fichiers de code laissés de côté (scripts, programmes).
    pub skipped: usize,
}

/// Modèle envoyé dans un catalogue GitHub (D-132).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplatePublished {
    /// Page du dépôt ou de la demande de fusion.
    pub url: String,
    /// `true` : demande de fusion ouverte (catalogue d'un autre compte) ; `false` : ajouté.
    pub pull_request: bool,
    pub files: usize,
    pub size: u64,
    /// Fichiers trop lourds pour GitHub (plus de 100 Mo), laissés de côté.
    #[serde(default)]
    pub too_large: Vec<String>,
}

/// Modèle d'un nouveau site (ancienne forme, gardée pour l'import WordPress).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteTemplate {
    /// Une page d'accueil à remplir.
    #[default]
    Blank,
    /// Site vitrine : accueil, à propos, contact, menu.
    Showcase,
    /// Blog : accueil, liste des articles, collection d'articles modifiable dans le CMS.
    Blog,
}

/// Résumé d'un site ouvert.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteSummary {
    pub path: String,
    pub name: String,
    pub base_url: Option<String>,
    pub pages: usize,
    pub layouts: usize,
    pub components: usize,
    pub collections: Vec<CollectionSummary>,
    /// Environnements de publication déclarés (`production`, `staging`…).
    pub environments: Vec<String>,
    /// Langue du site (`fr`).
    #[serde(default)]
    pub locale: String,
    /// Redirections (ancienne adresse, nouvelle adresse).
    #[serde(default)]
    pub redirects: Vec<(String, String)>,
}

/// Fichier média du site : fichier des dossiers copiés tels quels à la publication (images,
/// vidéos, sons, documents, polices), hors code (CSS, scripts, pages).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaFile {
    /// Adresse dans le site publié (`/media/2024/01/photo.jpg`).
    pub url: String,
    pub kind: MediaKind,
    /// Taille en octets.
    pub size: u64,
    /// Date de modification (secondes depuis 1970).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<i64>,
}

/// Format d'une vidéo ou d'un son (fiche d'un média, D-222).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaFormat {
    /// Conteneur : `MP4`, `QuickTime`, `WebM`, `Matroska`.
    pub container: String,
    /// Codec vidéo (`H.264`, `HEVC`, `VP9`, `AV1`…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<String>,
    /// Codec du son (`AAC`, `Opus`…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<String>,
}

/// Type d'un média, d'après l'extension de son fichier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Image,
    Video,
    Audio,
    Document,
    Font,
    /// Animation Lottie (`.lottie`).
    Animation,
    /// Modèle 3D (`.glb`, `.gltf`) ou scène Marmoset (`.mview`), D-160.
    Model,
    Other,
}

impl MediaKind {
    /// Type d'un fichier ; `None` : code ou fichier technique (pas un média).
    pub fn of(name: &str) -> Option<MediaKind> {
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match ext.as_str() {
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "avif" | "svg" | "ico" | "bmp" | "tif"
            | "tiff" | "heic" => MediaKind::Image,
            "mp4" | "webm" | "mov" | "m4v" | "ogv" => MediaKind::Video,
            "mp3" | "wav" | "ogg" | "oga" | "m4a" | "aac" | "flac" | "opus" => MediaKind::Audio,
            "pdf" | "doc" | "docx" | "odt" | "rtf" | "xls" | "xlsx" | "ods" | "csv" | "ppt"
            | "pptx" | "odp" | "key" | "pages" | "numbers" | "epub" => MediaKind::Document,
            "woff" | "woff2" | "ttf" | "otf" | "eot" => MediaKind::Font,
            "lottie" => MediaKind::Animation,
            "glb" | "gltf" | "mview" => MediaKind::Model,
            // Fichiers d'un glTF (données, textures compressées), éclairage HDR (D-160).
            "zip" | "rar" | "7z" | "gz" | "dmg" | "exe" | "msi" | "apk" | "usdz" | "vtt"
            | "srt" | "bin" | "ktx2" | "hdr" => MediaKind::Other,
            _ => return None,
        })
    }
}

/// Page HTML du site, proposée dans l'éditeur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorPageInfo {
    /// Adresse (`/agence/`).
    pub url: String,
    /// Titre de la page s'il est connu.
    #[serde(default)]
    pub title: String,
    /// Page fixe : identifiant ; `None` pour un contenu de collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Contenu : identifiant de sa collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    /// Gabarit de la page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// Contenu : nom de son fichier, sans extension.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Page en brouillon (non publiée).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub draft: bool,
    /// Nom de la page dans Revel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Page fixe : référencement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seo: Option<PageSeoInfo>,
}

/// Référencement d'une page fixe et endroit où il s'écrit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageSeoInfo {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub noindex: bool,
    /// `seo` dans un fichier de données : chemin des clés (`pages`, `agence`, `seo`) ; vide :
    /// variable de la page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub data_path: Vec<String>,
    /// `seo` calculé par une expression : non modifiable dans les paramètres de la page.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub computed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionSummary {
    pub id: String,
    pub folder: String,
    pub entries: usize,
}

/// Dossier de contenus (fichiers Markdown) du site qu'aucune collection ne lit encore : proposé
/// à la création d'une collection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CmsFolder {
    /// Dossier relatif au site (`src/content/actualites`).
    pub folder: String,
    /// Nombre de contenus.
    pub count: usize,
}

/// Collection de contenus, telle que l'affiche la vue CMS.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CmsCollection {
    pub id: String,
    /// Nom affiché (configuration de Pages CMS), sinon `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Dossier des fichiers, relatif au site.
    pub folder: String,
    /// Champs : schéma de la collection (`.pages.yml` de Pages CMS), sinon ceux trouvés dans
    /// les contenus.
    pub fields: Vec<CmsField>,
    /// Nom de la collection dans `.pages.yml` quand son schéma en vient (les références
    /// désignent une collection par ce nom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    /// Pages CMS garde les valeurs absentes du schéma en enregistrant un contenu
    /// (`settings.content.merge`) ; sinon il les retire.
    #[serde(default)]
    pub merge: bool,
    /// Tableau : champ principal, colonnes, tri (`view` de Pages CMS).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<CmsTableView>,
    /// Modèle du nom de fichier d'un nouveau contenu (`{fields.slug}.md`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    pub entries: Vec<CmsEntry>,
    /// Contenus traduits, par langue (fichiers du dossier de chaque autre langue du site, 3.8).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub locales: std::collections::BTreeMap<String, Vec<CmsEntry>>,
}

/// Présentation du tableau d'une collection.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CmsTableView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Ordre décroissant.
    #[serde(default)]
    pub descending: bool,
}

/// Champ d'une collection (types et options de Pages CMS).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CmsField {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Type (`string`, `text`, `rich_text`, `image`, `file`, `date`, `boolean`, `number`,
    /// `select`, `reference`, `object`, `block`, `code`, `list`) ; `None` : déduit des valeurs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Aide affichée au survol du libellé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub required: bool,
    /// Champ technique, caché par défaut dans la fiche.
    #[serde(default)]
    pub hidden: bool,
    /// Liste de valeurs de ce type.
    #[serde(default)]
    pub list: bool,
    /// Valeur d'un nouveau contenu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
    /// Options du type (format d'un texte riche, choix d'une liste, collection d'une référence,
    /// heure d'une date, motif…), telles qu'écrites dans `.pages.yml`.
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub options: serde_json::Value,
    /// Motif (expression régulière) d'un texte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// Message montré quand le motif n'est pas respecté (`pattern: { regex, message }`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern_message: Option<String>,
    /// Champs d'un objet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<CmsField>,
    /// Composant de `.pages.yml` dont le champ reprend la définition (partagée).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
}

/// Contenu d'une collection : en-tête du fichier Markdown et page publiée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CmsEntry {
    /// Nom du fichier, sans extension.
    pub file: String,
    /// Valeurs de l'en-tête (objet).
    pub data: serde_json::Value,
    /// Texte (Markdown) après l'en-tête.
    #[serde(default)]
    pub body: String,
    /// Adresse de sa page ; `None` : pas de page (ou contenu non publié).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Reprise des flux reliés à une collection (D-167).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FeedSyncReport {
    /// Articles lus dans les flux.
    pub items: usize,
    pub created: usize,
    pub updated: usize,
    pub unchanged: usize,
    /// Articles déjà repris d'un autre flux (même titre).
    #[serde(default)]
    pub duplicates: usize,
    /// Flux non lus : (adresse, raison).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<(String, String)>,
}

/// Résultat d'un import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportResult {
    pub site: SiteSummary,
    pub warnings: Vec<String>,
    /// Ce qui a été repris (bilan de fin d'import).
    #[serde(default)]
    pub stats: ImportStats,
}

/// Bilan chiffré d'un import (étape 7).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportStats {
    /// Outil qui a produit le site (Framer, Webflow, WordPress, Figma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    #[serde(default)]
    pub pages: usize,
    #[serde(default)]
    pub layouts: usize,
    /// Règles du panneau Styles.
    #[serde(default)]
    pub style_rules: usize,
    /// Animations reprises en animations Revel.
    #[serde(default)]
    pub animations: usize,
    /// Formulaires envoyés par Revel.
    #[serde(default)]
    pub forms: usize,
    #[serde(default)]
    pub collections: usize,
    /// Entrées de collections (articles, contenus du CMS).
    #[serde(default)]
    pub entries: usize,
    /// Fichiers téléchargés (site lu à son adresse, médias).
    #[serde(default)]
    pub files: usize,
}

/// Avancement d'un import lu en ligne : pages lues, fichiers téléchargés, octets reçus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportEvent {
    pub pages: usize,
    pub files: usize,
    pub bytes: u64,
}

/// Construction d'un site par Revel (D-88) : ce qui sera utilisé et téléchargé.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildPlan {
    /// Outil qui produit le site (« SvelteKit », « Hugo »…).
    pub tool: String,
    /// Outils nécessaires (Node.js, Hugo, Ruby de l'ordinateur).
    #[serde(default)]
    pub tools: Vec<BuildToolInfo>,
    /// Gestionnaire de paquets (`npm`, `pnpm`, `Yarn`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manager: Option<String>,
    /// Ce qui manque sur l'ordinateur : `ruby`, `go`, `build-script` ; construction impossible.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
    /// Fichier de verrouillage ignoré (`bun.lock`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_ignored: Option<String>,
}

/// Outil de construction : version, taille du téléchargement, déjà présent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildToolInfo {
    pub name: String,
    #[serde(default)]
    pub version: String,
    /// Taille à télécharger (octets), quand elle est connue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// Déjà téléchargé par Revel.
    #[serde(default)]
    pub installed: bool,
    /// Outil de l'ordinateur (Ruby), pas téléchargé par Revel.
    #[serde(default)]
    pub system: bool,
}

/// Avancement d'une construction : étape (`download`, `install`, `build`, `serve`, `read`),
/// détail, octets ou pages, dernière ligne du journal.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildProgress {
    pub step: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub done: u64,
    #[serde(default)]
    pub total: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
}

/// Outil de construction téléchargé par Revel (Réglages › Outils de construction).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledBuildTool {
    /// Identifiant (nom du dossier).
    pub id: String,
    pub name: String,
    pub version: String,
    pub size: u64,
}

/// Outils de construction et caches de Revel.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildTools {
    #[serde(default)]
    pub tools: Vec<InstalledBuildTool>,
    /// Taille des caches (paquets téléchargés).
    #[serde(default)]
    pub cache: u64,
}

/// Réglages d'un import de dossier.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportOptions {
    /// Remplacer le site Revel déjà présent.
    #[serde(default)]
    pub overwrite: bool,
    /// Langue du site si ses pages n'en déclarent pas.
    #[serde(default)]
    pub lang: String,
    /// Fichiers CSV des collections du CMS de Webflow (7.3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub csv: Vec<String>,
    /// Jeton de l'API de Webflow : contenus du CMS lus en ligne (7.3), jamais gardé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webflow_token: Option<String>,
}

/// Fichier d'export WordPress examiné avant import (7.6).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WxrProbe {
    /// Titre du site.
    pub title: String,
    /// Adresse du site d'origine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    pub pages: usize,
    pub posts: usize,
    /// Images et fichiers joints.
    pub media: usize,
}

/// Fichier Figma lu avant import (7.5) : cadres de premier niveau de chaque page du fichier.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigmaFile {
    pub key: String,
    pub name: String,
    pub canvases: Vec<FigmaCanvas>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigmaCanvas {
    pub id: String,
    pub name: String,
    pub frames: Vec<FigmaFrame>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FigmaFrame {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
}

/// Nature d'un dossier à importer (7.1, 7.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportKind {
    /// Projet Eleventy.
    Eleventy,
    /// Site HTML statique.
    Static,
    /// Site à construire par son outil (SvelteKit, Next…), non importé (D-80).
    NeedsBuild,
    /// Rien d'importable à la racine.
    Unknown,
}

/// Examen d'un dossier avant import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportProbe {
    pub kind: ImportKind,
    /// Pages HTML trouvées (site statique).
    #[serde(default)]
    pub pages: usize,
    /// Outil de construction (site à construire).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// Sous-dossiers de pages importables (`dist`, `docs`…).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<String>,
    /// Le dossier contient déjà un site Revel.
    #[serde(default)]
    pub has_site: bool,
    /// Outil qui a produit les pages (export Webflow, site lu chez Framer…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_with: Option<String>,
    /// Fichiers CSV du CMS de Webflow trouvés à la racine du dossier.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub csv: Vec<String>,
}

/// Dépôt copié depuis Git (7.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClonedRepo {
    /// Dossier de la copie.
    pub path: String,
    /// Nom du dépôt.
    pub name: String,
    /// Sous-dossier nommé dans l'adresse (`…/tree/main/docs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subdir: Option<String>,
    /// Un fichier de licence est présent à la racine du dépôt.
    #[serde(default)]
    pub license: bool,
}

/// Avancement d'une copie de dépôt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloneEvent {
    pub received: usize,
    pub total: usize,
}

/// Étape de génération.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildPhase {
    Pages,
    Copies,
    Images,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum BuildEvent {
    Progress {
        phase: BuildPhase,
        done: usize,
        total: usize,
    },
    Finished(BuildSummary),
    Failed(Failure),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildSummary {
    pub environment: String,
    /// Dossier produit.
    pub out_dir: String,
    pub generated: usize,
    pub copied: usize,
    pub images_produced: usize,
    pub images_cached: usize,
    pub images_failed: usize,
    pub seconds: f32,
    pub warnings: Vec<String>,
}

/// Hébergement configuré pour un site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostingProfile {
    pub id: String,
    pub name: String,
    /// Environnement généré pour cet hébergement (`production`, `staging`…).
    pub environment: String,
    pub target: HostingTarget,
    /// Avant de publier : changements enregistrés et versions synchronisées avec le dépôt du site
    /// (D-25), quand le site a des versions et un dépôt distant.
    #[serde(default = "yes")]
    pub sync_versions: bool,
    /// Adresse du site publié par cet hébergement (« Voir le site ») ; à défaut, l'adresse publique
    /// du site pour l'environnement de production.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_url: Option<String>,
    /// Hébergeur choisi à la mise en ligne (`hosting::PRESETS`, `ovh`…) : guides du nom de domaine
    /// et des formulaires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
}

/// Connexion d'essai à un hébergement SFTP (5.3) : clé du serveur à enregistrer, dossiers où
/// peut aller le site.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostProbe {
    /// Clé du serveur (format `known_hosts`).
    pub server_key: String,
    /// Empreinte SHA-256 de la clé.
    pub fingerprint: String,
    /// Dossiers trouvés pour le site, relatifs au dossier personnel (`www/`, `public_html/`…).
    pub folders: Vec<String>,
    /// Dossier proposé (signalé, jamais choisi d'office : D-202).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested: Option<String>,
    /// Domaine du site (sans `www.`), quand il est connu : dit pourquoi un dossier est proposé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HostingTarget {
    Sftp {
        host: String,
        port: u16,
        user: String,
        /// Dossier distant relatif au dossier personnel (ex. `www/`).
        remote_dir: String,
        /// Clé du serveur enregistrée (format `known_hosts`) ; `None` avant la première connexion.
        known_host_key: Option<String>,
    },
    /// GitHub Pages : le site généré est envoyé sur une branche du dépôt, servie par GitHub.
    GithubPages {
        /// Dépôt `proprietaire/nom`.
        repo: String,
        /// Branche publiée (`gh-pages` par défaut), réservée au site généré.
        branch: String,
        /// Domaine personnalisé (`www.exemple.fr`) ; `None` : adresse `*.github.io`.
        #[serde(default)]
        custom_domain: Option<String>,
    },
}

impl HostingTarget {
    /// Identifiant de capacités (`revel-deploy::providers`).
    pub fn provider_id(&self) -> &'static str {
        match self {
            Self::Sftp { .. } => "sftp-apache",
            Self::GithubPages { .. } => "github-pages",
        }
    }
}

/// Connexion d'un compte GitHub (autorisation par code sur github.com).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum GithubEvent {
    /// Code à saisir sur `verification_uri`.
    Code {
        user_code: String,
        verification_uri: String,
        expires_in: u64,
    },
    Connected {
        login: String,
    },
    Failed(Failure),
}

/// Échec d'une commande : clé de traduction (`error-…` dans `revel-i18n`) et paramètres.
///
/// Le cœur ne produit pas de phrases : l'interface, la ligne de commande ou le serveur MCP
/// affichent l'échec dans la langue de l'utilisateur. `detail` porte le message technique
/// d'origine (système, serveur distant), non traduit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub key: String,
    #[serde(default)]
    pub args: Vec<(String, String)>,
}

impl Failure {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            args: Vec::new(),
        }
    }

    pub fn arg(mut self, name: &str, value: impl Into<String>) -> Self {
        self.args.push((name.to_string(), value.into()));
        self
    }

    /// Échec sans traduction dédiée : message technique seul.
    pub fn detail(message: impl Into<String>) -> Self {
        Self::new("error-detail").arg("detail", message)
    }
}

/// Avertissement d'hébergement : clé de traduction et paramètres.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostWarning {
    pub blocking: bool,
    pub key: String,
    pub args: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum DeployEvent {
    /// Génération préalable. Variante à champ nommé : `BuildEvent` porte lui aussi une
    /// étiquette `event`, qui entrerait en conflit avec celle-ci si elle était aplatie.
    Building {
        build: BuildEvent,
    },
    Warnings {
        warnings: Vec<HostWarning>,
    },
    Connected {
        server_key: String,
    },
    /// Récupération de la version en ligne (dépôt Git) : objets reçus / attendus.
    Fetching {
        done: usize,
        total: usize,
    },
    /// Lecture des fichiers du site généré.
    Preparing {
        done: usize,
        total: usize,
    },
    Planned {
        upload: usize,
        delete: usize,
        bytes: u64,
        total: usize,
    },
    Uploaded {
        done: usize,
        total: usize,
    },
    Deleted {
        done: usize,
        total: usize,
    },
    /// Contrôles du site généré (5.4) : liens cassés, images lourdes ou sans texte alternatif,
    /// pages sans titre. Une publication s'arrête ensuite (`Failed`, `error-publish-checks`) si
    /// elle n'a pas été demandée « quand même » ; une vérification continue.
    Checks {
        checks: Vec<SiteCheck>,
    },
    Finished(DeploySummary),
    Failed(Failure),
}

/// Vérification d'un nom de domaine par Revel (5.7), sans service extérieur : adresses du
/// domaine (résolveur du système), réponse en HTTPS, page d'accueil identique à celle publiée.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainStatus {
    /// Domaine vérifié (`lumen.example`).
    pub domain: String,
    /// Adresses IP trouvées (vide : le domaine ne pointe nulle part).
    pub addresses: Vec<String>,
    /// Adresses attendues quand l'hébergeur les publie (GitHub Pages) ; vide sinon.
    pub expected: Vec<String>,
    /// Réponse en HTTPS avec un certificat valide.
    pub https: bool,
    /// Réponse en HTTP (sans chiffrement).
    pub http: bool,
    /// Page d'accueil reçue identique à la dernière publiée sur cet hébergement ; `None` : rien à
    /// comparer (pas encore publié, pas de réponse).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serves_site: Option<bool>,
    /// Raison de l'échec HTTPS (certificat, délai…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub https_error: Option<String>,
}

/// État d'une adresse d'un autre site vérifiée par Revel (plan du site, D-107).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkState {
    /// Répond.
    Ok,
    /// Répond, à une autre adresse (page déplacée) : `final_url`.
    Redirected,
    /// Introuvable (404, 410 ; vidéo supprimée).
    Missing,
    /// Vidéo privée ou dont l'intégration est refusée.
    Restricted,
    /// Le site refuse les vérifications automatiques (connexion demandée, 403, 429, 999) : à
    /// ouvrir dans un navigateur.
    Blocked,
    /// Erreur du site (5xx, réponse inattendue).
    Failing,
    /// Pas de réponse (adresse inconnue, délai, certificat).
    Unreachable,
}

/// Résultat de la vérification d'une adresse (D-107).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkCheck {
    pub url: String,
    pub state: LinkState,
    /// Code HTTP reçu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Adresse finale d'une page redirigée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_url: Option<String>,
    /// Raison d'une absence de réponse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Date de la vérification (secondes depuis 1970).
    pub checked: i64,
}

/// Point à vérifier avant de publier (5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteCheck {
    pub kind: CheckKind,
    /// Adresse de la page concernée.
    pub page: String,
    /// Lien ou image en cause (vide pour une page sans titre).
    pub target: String,
    /// Taille de l'image (octets), pour une image trop lourde.
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckKind {
    BrokenLink,
    HeavyImage,
    MissingAlt,
    NoTitle,
    /// Icône du site qu'aucun moteur de recherche Google n'affichera (D-241) : ni SVG carré, ni
    /// image carrée de 48 px ou d'un multiple de 48. `target` : première icône de l'accueil.
    SearchIcon,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeploySummary {
    pub uploaded: usize,
    pub deleted: usize,
    pub total_files: usize,
    pub bytes: u64,
    pub dry_run: bool,
    /// Clé du serveur reçue (à confirmer par l'utilisateur à la première connexion).
    pub server_key: String,
    pub server_fingerprint: String,
    /// La clé vient d'être enregistrée (première connexion).
    pub key_recorded: bool,
    /// Adresse publique du site, si l'hébergeur la fournit.
    #[serde(default)]
    pub url: Option<String>,
    /// GitHub Pages vient d'être activé : la mise en ligne peut prendre quelques minutes.
    #[serde(default)]
    pub pages_enabled: bool,
}

/// Réglages de l'application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    /// Langue de l'interface (`fr`, `en`).
    pub lang: String,
    /// Thème : `system`, `dark` ou `light`.
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Logo de Revel dans l'interface : `light` (version claire, dans les deux thèmes, par défaut)
    /// ou `dark` (charte des apps, section 5).
    #[serde(default = "default_logo")]
    pub logo: String,
    /// Couleur d'accent (`#rrggbb`) ; `None` : interface neutre, sans accent.
    #[serde(default)]
    pub accent: Option<String>,
    /// Version des couleurs par défaut des réglages enregistrés (D-238) : 0 avant la 1.0.5 (accent
    /// par défaut `#3D7EFF`), [`ACCENT_REVISION`] ensuite. Sert à ne remplacer l'ancien accent par
    /// défaut qu'une fois : un bleu choisi ensuite reste choisi.
    #[serde(default)]
    pub accent_revision: u32,
    /// Éléments qui prennent la couleur d'accent : `minimal` (focus et contour du plan de
    /// travail), `standard` (aussi l'action principale et la sélection), `full` (aussi les onglets,
    /// choix et éléments actifs).
    #[serde(default = "default_accent_scope")]
    pub accent_scope: String,
    /// Dossier où sont créés les nouveaux sites ; `None` : dossier `Projects` à côté de
    /// l'application quand il est modifiable (Windows, AppImage), sinon `Documents/Revel`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projects_dir: Option<String>,
    /// Mises à jour : préversions proposées aussi (versions d'essai publiées sur GitHub, D-86).
    #[serde(default)]
    pub prereleases: bool,
    /// Nom qui signe les versions enregistrées du site (travail à plusieurs, D-89), affiché dans le
    /// profil (en haut à droite) ; `None` : nom du compte GitHub connecté.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Photo du profil (image carrée en `data:`, D-106) ; `None` : photo du compte GitHub connecté.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// Travail à plusieurs : versions du dépôt commun reçues d'elles-mêmes, versions enregistrées
    /// envoyées aussitôt (D-108).
    #[serde(default = "yes")]
    pub auto_sync: bool,
    /// Raccourcis changés (D-125) : action (`undo`, `palette`…) → touches (`Ctrl+Shift+Z`) ;
    /// vide : raccourci retiré. Les autres gardent leurs touches par défaut.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub shortcuts: std::collections::BTreeMap<String, String>,
    /// Familles masquées dans la recherche rapide (Ctrl+K) : `palette-pages`, `palette-layers`…
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palette_hidden: Vec<String>,
    /// Couleurs fonctionnelles de l'interface changées (D-125) : `comp` (composants), `set`
    /// (valeur réglée ici), `inherit` (valeur héritée), `auto` (traduction à relire) → `#rrggbb`.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub ui_colors: std::collections::BTreeMap<String, String>,
    /// Liens entre variantes du canevas des composants (D-125) : `curve` (courbe, comme Blender),
    /// `square` (en équerre, par défaut depuis D-126), `straight` (droits).
    #[serde(default = "default_links")]
    pub variant_links: String,
    /// Bout des liens entre variantes : `arrow` (flèche) ou `dot` (rond, comme Blender ; par défaut).
    #[serde(default = "default_link_end")]
    pub variant_link_end: String,
    /// Catalogues de templates partagés (D-132) : dépôts GitHub publics `propriétaire/nom`,
    /// réunis dans l'onglet « Catalogue » de « Nouveau site » ; le premier reçoit les envois par
    /// défaut.
    #[serde(default = "default_catalogs")]
    pub template_catalogs: Vec<String>,
    /// Bibliothèques d'icônes en ligne (D-205), en plus des icônes de Revel ; Lucide au départ.
    #[serde(default = "default_icon_libraries")]
    pub icon_libraries: Vec<IconLibrary>,
    /// Élément ajouté montré dans les calques : le panneau « Calques » passe devant (D-175).
    #[serde(default = "yes")]
    pub reveal_inserted: bool,
    /// Classes montrées (champ des classes du panneau Styles, panneau « Classes ») ; sans elles
    /// (par défaut, D-178), chaque élément se règle seul, comme dans Framer.
    #[serde(default)]
    pub classes: bool,
    /// Publication : fichiers lourds signalés (images et médias volumineux, limite par fichier
    /// de l'hébergeur) ; désactivable (D-178).
    #[serde(default = "yes")]
    pub warn_heavy_media: bool,
    /// Éditeur ouvert en « Canevas libre » (D-188) ; sans lui (par défaut), page ajustée à la zone.
    #[serde(default)]
    pub start_free: bool,
    /// Éditeur ouvert en « Tous les écrans » (D-188), qui entraîne le canevas libre.
    #[serde(default)]
    pub start_side: bool,
}

/// Catalogues ajoutés par l'utilisateur ; les modèles de Revel viennent de son propre dépôt (D-194).
fn default_catalogs() -> Vec<String> {
    Vec::new()
}

fn default_links() -> String {
    "square".into()
}

fn default_link_end() -> String {
    "dot".into()
}

fn default_theme() -> String {
    "system".into()
}

fn default_logo() -> String {
    "light".into()
}

fn default_accent_scope() -> String {
    "full".into()
}

/// Accent par défaut (D-238) : celui de Cleis (Cleis D-178), relevé dans l'interface à 3,6:1
/// contre le fond pour les traits et textes.
pub const DEFAULT_ACCENT: &str = "#494a6a";
/// Accent par défaut jusqu'à la 1.0.4.
pub const OLD_DEFAULT_ACCENT: &str = "#3D7EFF";
/// Version courante des couleurs par défaut.
pub const ACCENT_REVISION: u32 = 1;

impl AppSettings {
    /// Réglages enregistrés par une version antérieure, mis à jour une fois : l'ancien accent par
    /// défaut devient le nouveau.
    pub fn upgraded(mut self) -> Self {
        if self.accent_revision < ACCENT_REVISION {
            if self
                .accent
                .as_deref()
                .is_some_and(|a| a.eq_ignore_ascii_case(OLD_DEFAULT_ACCENT))
            {
                self.accent = Some(DEFAULT_ACCENT.into());
            }
            self.accent_revision = ACCENT_REVISION;
        }
        self
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            lang: "en".into(),
            theme: default_theme(),
            logo: default_logo(),
            accent: Some(DEFAULT_ACCENT.into()),
            accent_revision: ACCENT_REVISION,
            accent_scope: default_accent_scope(),
            projects_dir: None,
            prereleases: false,
            author: None,
            avatar: None,
            auto_sync: true,
            shortcuts: Default::default(),
            palette_hidden: Vec::new(),
            ui_colors: Default::default(),
            variant_links: default_links(),
            variant_link_end: default_link_end(),
            template_catalogs: default_catalogs(),
            icon_libraries: default_icon_libraries(),
            reveal_inserted: true,
            classes: false,
            warn_heavy_media: true,
            start_free: false,
            start_side: false,
        }
    }
}

/// Mises à jour de Revel (6.6) : vérifiées et signées, lues sur les versions publiées.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCheck {
    /// Mises à jour possibles pour cette version (installateur officiel, clé de vérification
    /// présente) ; fausses pour une version construite à la main.
    pub enabled: bool,
    /// Version proposée, plus récente que celle-ci.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available: Option<UpdateInfo>,
}

/// Version proposée par les mises à jour.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    /// Notes de la version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Préversion (proposée seulement si les préversions sont demandées, D-86).
    #[serde(default)]
    pub prerelease: bool,
}

/// Texte à traduire automatiquement (D-36).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslateItem {
    pub text: String,
    /// `plain`, `markdown` ou `html` ; absente : devinée d'après le texte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

/// Langue de traduction automatique (réglages de l'application, D-36).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslatePack {
    /// Code de la langue (`de`).
    pub code: String,
    pub state: PackState,
    /// Taille à télécharger et taille une fois installée, en octets.
    pub download: u64,
    pub disk: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackState {
    /// Livrée avec Revel, en service.
    Bundled,
    /// Livrée avec Revel, retirée par l'utilisateur (remise en service sans téléchargement).
    BundledOff,
    /// Téléchargée.
    Installed,
    /// À télécharger.
    Available,
}

/// Avancement du téléchargement d'une langue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum TranslateEvent {
    Progress { done: u64, total: u64 },
    Preparing,
}

/// Police du site (3.9, D-24) : famille déclarée par des règles `@font-face` de la feuille de
/// style, fichiers servis par le site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontFamily {
    pub family: String,
    pub faces: Vec<FontFace>,
    /// Règles de style qui l'utilisent (`font-family`).
    pub uses: usize,
    /// Taille des fichiers, en octets.
    pub size: u64,
}

/// Graisse et style d'une police (plusieurs règles `@font-face` : jeux de caractères).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontFace {
    /// `400`, `700`, `100 900` (police variable).
    pub weight: String,
    /// `normal` ou `italic`.
    pub style: String,
    /// Adresses des fichiers.
    pub files: Vec<String>,
}

/// Police du catalogue de Google Fonts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleFont {
    pub family: String,
    pub category: String,
    /// `400`, `400i`, `700`…
    pub variants: Vec<String>,
}

/// Fichier de police importé (contenu en base64), graisse et style choisis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontUpload {
    pub name: String,
    pub data: String,
    pub weight: String,
    #[serde(default)]
    pub italic: bool,
}

/// Versions du site (3.10, D-25) : état du dépôt Git du dossier du site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionsStatus {
    pub branch: String,
    /// Fichiers changés depuis la dernière version.
    pub changes: usize,
    /// Dépôt distant (`origin`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<String>,
    /// Versions à envoyer, versions en ligne à récupérer (selon la dernière synchronisation).
    pub ahead: usize,
    pub behind: usize,
    /// Compte GitHub connecté (nécessaire pour un dépôt GitHub).
    pub github: bool,
}

/// Version enregistrée du site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionInfo {
    pub id: String,
    pub message: String,
    pub author: String,
    /// Secondes depuis 1970.
    pub time: i64,
    /// Fichiers changés par cette version.
    pub files: usize,
    /// Fusion de versions faites ailleurs (Pages CMS).
    pub merge: bool,
}

/// Fichier changé : `added`, `modified`, `deleted`, `renamed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChange {
    pub path: String,
    pub change: String,
}

/// Ce qu'une version change, en clair (D-209) : une rubrique par nature (`pages`, `components`,
/// `styles`, `content`, `media`, `site`, `other`), chaque élément nommé avec ses changements.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct VersionSummary {
    pub groups: Vec<SummaryGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryGroup {
    pub kind: String,
    pub items: Vec<SummaryItem>,
}

/// Élément changé : `added`, `modified`, `deleted` ; nom lisible ; détails (clé de traduction
/// `version-sum-*` et ses valeurs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryItem {
    pub change: String,
    pub name: String,
    #[serde(default)]
    pub details: Vec<SummaryDetail>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryDetail {
    pub key: String,
    #[serde(default)]
    pub args: Vec<(String, String)>,
}

/// Ligne d'une comparaison : `+`, `-` ou ` `.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: char,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub old: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new: Option<u32>,
    pub text: String,
}

/// Résultat d'une synchronisation avec le dépôt distant.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncInfo {
    pub pulled: usize,
    pub pushed: usize,
    pub merged: bool,
    /// Fichiers modifiés des deux côtés : rien n'a été changé, choix à faire.
    #[serde(default)]
    pub conflicts: Vec<String>,
    /// Endroits du site modifiés des deux côtés, à choisir un par un (D-89).
    #[serde(default)]
    pub items: Vec<SyncConflictItem>,
}

/// Résultat d'une synchronisation automatique (D-108) : versions reçues sans en enregistrer,
/// versions enregistrées envoyées.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiveInfo {
    /// Versions reçues.
    pub pulled: usize,
    /// Auteurs des versions reçues.
    #[serde(default)]
    pub authors: Vec<String>,
    /// Versions faites des deux côtés, rien en cours : fusion enregistrée et envoyée.
    #[serde(default)]
    pub merged: bool,
    /// Versions envoyées.
    #[serde(default)]
    pub pushed: usize,
    /// Versions faites des deux côtés et changements en cours : réunies au prochain
    /// enregistrement d'une version.
    #[serde(default)]
    pub waiting: bool,
    /// Endroits modifiés des deux côtés : rien n'a été changé, vérification à faire.
    #[serde(default)]
    pub conflicts: Vec<String>,
    #[serde(default)]
    pub items: Vec<SyncConflictItem>,
}

/// Endroit du site modifié des deux côtés (D-89) : où, et les deux versions en aperçu.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncConflictItem {
    /// Fichier (`site.revel.json`) et chemin dans le document : identifiant du choix.
    pub file: String,
    pub id: String,
    /// `page`, `layout`, `component`, `collection`, `styles`, `settings`, `site`, `data`.
    pub area: String,
    /// Nom de l'endroit (adresse de la page, nom du composant…).
    #[serde(default)]
    pub name: String,
    /// Élément concerné (`<h1>`, `.hero`), s'il y en a un.
    #[serde(default)]
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ours: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theirs: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ancien_accent_par_defaut_remplace_une_fois() {
        // Réglages de la 1.0.4 : ancien bleu par défaut → accent de Cleis, étendue gardée.
        let old: AppSettings =
            serde_json::from_str(r##"{"lang":"fr","accent":"#3D7EFF","accent_scope":"full"}"##)
                .unwrap();
        let up = old.upgraded();
        assert_eq!(up.accent.as_deref(), Some(DEFAULT_ACCENT));
        assert_eq!(up.accent_revision, ACCENT_REVISION);
        assert_eq!(up.accent_scope, "full");
        // Bleu choisi après la mise à jour : gardé.
        let mut chosen = up.clone();
        chosen.accent = Some(OLD_DEFAULT_ACCENT.into());
        let back: AppSettings =
            serde_json::from_str(&serde_json::to_string(&chosen).unwrap()).unwrap();
        assert_eq!(back.upgraded().accent.as_deref(), Some(OLD_DEFAULT_ACCENT));
        // Autre couleur ou interface neutre : gardées.
        let other: AppSettings =
            serde_json::from_str(r##"{"lang":"fr","accent":"#1F9D6B"}"##).unwrap();
        assert_eq!(other.upgraded().accent.as_deref(), Some("#1F9D6B"));
        let neutral: AppSettings = serde_json::from_str(r#"{"lang":"fr","accent":null}"#).unwrap();
        assert_eq!(neutral.upgraded().accent, None);
        // Nouvelle installation : accent de Cleis, étendue « Étendue ».
        let d = AppSettings::default();
        assert_eq!(d.accent.as_deref(), Some(DEFAULT_ACCENT));
        assert_eq!(d.accent_scope, "full");
    }

    #[test]
    fn licences_connues() {
        assert_eq!(known_icon_license("Ionic-Team/ionicons/"), Some("MIT"));
        assert_eq!(
            known_icon_license("simple-icons/simple-icons"),
            Some("CC0-1.0")
        );
        assert_eq!(known_icon_license("someone/icons"), None);
        // Bibliothèques proposées : même licence que la table.
        for l in suggested_icon_libraries() {
            assert_eq!(known_icon_license(&l.repo), Some(l.license.as_str()));
        }
    }

    #[test]
    fn evenements_json() {
        let e = DeployEvent::Planned {
            upload: 2,
            delete: 1,
            bytes: 10,
            total: 5,
        };
        let j = serde_json::to_string(&e).unwrap();
        assert_eq!(
            j,
            r#"{"event":"planned","upload":2,"delete":1,"bytes":10,"total":5}"#
        );
        assert_eq!(serde_json::from_str::<DeployEvent>(&j).unwrap(), e);
        let t = HostingTarget::Sftp {
            host: "h".into(),
            port: 22,
            user: "u".into(),
            remote_dir: "www/".into(),
            known_host_key: None,
        };
        assert!(
            serde_json::to_string(&t)
                .unwrap()
                .starts_with(r#"{"kind":"sftp""#)
        );
        let b = DeployEvent::Building {
            build: BuildEvent::Progress {
                phase: BuildPhase::Images,
                done: 1,
                total: 2,
            },
        };
        let j = serde_json::to_string(&b).unwrap();
        assert_eq!(
            j,
            r#"{"event":"building","build":{"event":"progress","phase":"images","done":1,"total":2}}"#
        );
        assert_eq!(serde_json::from_str::<DeployEvent>(&j).unwrap(), b);
        let f = DeployEvent::Failed(Failure::new("error-sftp-auth"));
        let j = serde_json::to_string(&f).unwrap();
        assert_eq!(j, r#"{"event":"failed","key":"error-sftp-auth","args":[]}"#);
        assert_eq!(serde_json::from_str::<DeployEvent>(&j).unwrap(), f);
    }
}

/// Données des réglages lisibles (3.12) : valeurs des chemins de données demandés (dans l'ordre),
/// leur libellé dans Pages CMS, contenus des collections demandées.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReadableData {
    pub values: Vec<Option<serde_json::Value>>,
    pub labels: Vec<Option<String>>,
    pub entries: Vec<PickEntry>,
}

/// Contenu d'une collection proposé dans une liste de contenus mis en avant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickEntry {
    /// Collection (`projets`).
    pub collection: String,
    /// Identifiant écrit dans la liste (`data.slug`).
    pub slug: String,
    pub title: String,
}

/// Serveur des assistants IA (étape 4) : réglages et état, pour Réglages › Assistants IA.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct McpStatus {
    pub enabled: bool,
    pub port: u16,
    /// Clé d'accès exigée par le serveur HTTP (`Authorization: Bearer …`).
    pub token: String,
    /// Adresse MCP (HTTP en flux).
    pub url: String,
    pub running: bool,
    /// Échec du dernier démarrage (port occupé…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Programme à lancer par les assistants en stdio (`<programme> --mcp`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
}

/// Modification faite par un assistant (dernières actions, Réglages › Assistants IA).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpActivity {
    /// Heure (millisecondes depuis 1970).
    pub at: u64,
    /// Assistant (nom donné par l'assistant : `claude-ai`, `codex-mcp-client`…).
    pub client: String,
    /// Outil (`set_text`, `set_styles`…).
    pub tool: String,
    /// Élément, sélecteur, chemin de données ou page visés.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

/// Destination de publication et ce qui reste à y publier (5.1).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishDestination {
    /// Identifiant de l'hébergement.
    pub profile: String,
    pub name: String,
    /// Environnement généré (`production` : site public).
    pub environment: String,
    /// Adresse du site en ligne, si connue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Dernière publication (millisecondes depuis 1970) ; `None` : jamais publié depuis Revel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_at: Option<i64>,
    /// Publication précédente gardée (revenir en arrière, 5.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_at: Option<i64>,
    /// Pages modifiées depuis la dernière publication (vide : à jour ; jamais publié : vide aussi).
    #[serde(default)]
    pub changes: Vec<PageChange>,
    /// Accès disponibles (mot de passe enregistré ou compte GitHub connecté).
    pub ready: bool,
}

/// Page modifiée depuis la dernière publication.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageChange {
    pub url: String,
    /// Titre ou nom de la page (vide : l'adresse suffit).
    pub title: String,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Changed,
    Removed,
    /// Styles, médias ou scripts du site (une seule ligne).
    Files,
}
