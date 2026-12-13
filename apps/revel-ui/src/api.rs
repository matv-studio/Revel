//! Appels au cœur de Revel (commandes Tauri) depuis l'interface.

use js_sys::{Array, Function, Object, Reflect};
use revel_protocol::{
    AppSettings, BuildEvent, DeployEvent, Failure, GithubEvent, HostingProfile, ImportResult,
    RecentSite, SiteSummary,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    async fn raw_invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

/// Résultat d'un appel : l'échec est une clé de traduction (voir `Failure`).
pub type Res<T> = Result<T, Failure>;

/// Appel d'une commande ; échec explicite hors de l'application (interface ouverte dans un navigateur).
async fn tauri_invoke(cmd: &str, args: JsValue) -> Res<JsValue> {
    let present = Reflect::get(&web_window(), &"__TAURI__".into())
        .map(|v| !v.is_undefined())
        .unwrap_or(false);
    if !present {
        return Err(Failure::new("error-no-desktop"));
    }
    raw_invoke(cmd, args).await.map_err(failure)
}

/// Échec renvoyé par une commande : `Failure` sérialisé, sinon message brut.
fn failure(e: JsValue) -> Failure {
    serde_wasm_bindgen::from_value::<Failure>(e.clone())
        .unwrap_or_else(|_| Failure::detail(err_text(e)))
}

fn de<R: DeserializeOwned>(v: JsValue) -> Res<R> {
    serde_wasm_bindgen::from_value(v).map_err(|e| Failure::detail(e.to_string()))
}

fn to_js<T: Serialize>(v: &T) -> JsValue {
    v.serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .unwrap_or(JsValue::NULL)
}

fn err_text(e: JsValue) -> String {
    e.as_string()
        .or_else(|| js_sys::JSON::stringify(&e).ok().and_then(|s| s.as_string()))
        .unwrap_or_else(|| "?".into())
}

async fn call<A: Serialize, R: DeserializeOwned>(cmd: &str, args: &A) -> Res<R> {
    de(tauri_invoke(cmd, to_js(args)).await?)
}

/// Canal Tauri : chaque message reçu est désérialisé et transmis à `f`.
fn channel<E: DeserializeOwned + 'static>(f: impl Fn(E) + 'static) -> Res<JsValue> {
    let tauri = Reflect::get(&web_window(), &"__TAURI__".into()).map_err(failure)?;
    if tauri.is_undefined() {
        return Err(Failure::new("error-no-desktop"));
    }
    let core = Reflect::get(&tauri, &"core".into()).map_err(failure)?;
    let ctor: Function = Reflect::get(&core, &"Channel".into())
        .map_err(failure)?
        .dyn_into()
        .map_err(failure)?;
    let ch = Reflect::construct(&ctor, &Array::new()).map_err(failure)?;
    let cb = Closure::<dyn Fn(JsValue)>::new(move |msg: JsValue| {
        if let Ok(e) = serde_wasm_bindgen::from_value::<E>(msg) {
            f(e);
        }
    });
    Reflect::set(&ch, &"onmessage".into(), cb.as_ref().unchecked_ref()).map_err(failure)?;
    cb.forget();
    Ok(ch)
}

fn web_window() -> JsValue {
    js_sys::global().into()
}

async fn call_with_channel<A: Serialize, R: DeserializeOwned, E: DeserializeOwned + 'static>(
    cmd: &str,
    args: &A,
    on_event: impl Fn(E) + 'static,
) -> Res<R> {
    let obj: Object = to_js(args).dyn_into().map_err(failure)?;
    Reflect::set(&obj, &"onEvent".into(), &channel(on_event)?).map_err(failure)?;
    de(tauri_invoke(cmd, obj.into()).await?)
}

#[derive(Serialize)]
struct NoArgs {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PathArg<'a> {
    path: &'a str,
}

pub async fn settings() -> Res<AppSettings> {
    call("get_settings", &NoArgs {}).await
}

pub async fn set_settings(settings: &AppSettings) -> Res<()> {
    #[derive(Serialize)]
    struct A<'a> {
        settings: &'a AppSettings,
    }
    call("set_settings", &A { settings }).await
}

pub async fn recent_sites() -> Res<Vec<RecentSite>> {
    call("recent_sites", &NoArgs {}).await
}

pub async fn forget_site(path: &str) -> Res<()> {
    call("forget_site", &PathArg { path }).await
}

#[derive(Serialize)]
struct ThumbArgs<'a> {
    path: &'a str,
    color: Option<&'a str>,
    homepage: bool,
}

/// Vignette d'un site dans l'accueil : couleur (`None` : tirée du nom) ou page d'accueil.
pub async fn set_site_thumb(path: &str, color: Option<&str>, homepage: bool) -> Res<()> {
    call(
        "set_site_thumb",
        &ThumbArgs {
            path,
            color,
            homepage,
        },
    )
    .await
}

#[derive(Serialize)]
struct ThumbData<'a> {
    path: &'a str,
    data: &'a str,
}

/// Image de la page d'accueil d'un site (JPEG, adresse `data:`).
pub async fn save_site_thumb(path: &str, data: &str) -> Res<()> {
    call("save_site_thumb", &ThumbData { path, data }).await
}

/// Site mis à la corbeille du système et retiré de la liste.
pub async fn delete_site(path: &str) -> Res<()> {
    call("delete_site", &PathArg { path }).await
}

pub async fn delete_site_forever(path: &str) -> Res<()> {
    call("delete_site_forever", &PathArg { path }).await
}

/// Sélection d'un dossier (fenêtre du système). `None` si annulé.
pub async fn pick_folder() -> Res<Option<String>> {
    pick_folder_at(None).await
}

/// Sélection d'un dossier, en partant de `start` s'il est donné.
pub async fn pick_folder_at(start: Option<&str>) -> Res<Option<String>> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Opts<'a> {
        directory: bool,
        multiple: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        default_path: Option<&'a str>,
    }
    #[derive(Serialize)]
    struct A<'a> {
        options: Opts<'a>,
    }
    call(
        "plugin:dialog|open",
        &A {
            options: Opts {
                directory: true,
                multiple: false,
                default_path: start,
            },
        },
    )
    .await
}

/// Dossier proposé pour les nouveaux sites (`Documents/Revel`).
pub async fn default_sites_dir() -> Res<String> {
    call("default_sites_dir", &NoArgs {}).await
}

/// Dossier qui sera créé pour un nouveau site.
pub async fn site_folder(parent: &str, name: &str) -> Res<String> {
    #[derive(Serialize)]
    struct A<'a> {
        parent: &'a str,
        name: &'a str,
    }
    call("site_folder", &A { parent, name }).await
}

/// Crée un site d'après un modèle (`blank` : vide) dans un nouveau dossier de `parent`.
pub async fn create_site(
    parent: &str,
    name: &str,
    lang: &str,
    template: &str,
    scheme: &str,
) -> Res<SiteSummary> {
    call(
        "create_site",
        &serde_json::json!({ "parent": parent, "name": name, "lang": lang, "template": template, "scheme": scheme }),
    )
    .await
}

/// Modèles proposés à la création d'un site (D-128).
/// État des modèles de Revel après lecture du catalogue en ligne (D-194).
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
pub struct TemplatesState {
    #[serde(default)]
    pub count: usize,
    #[serde(default)]
    pub updated: bool,
    #[serde(default)]
    pub offline: bool,
    #[serde(default)]
    pub saved: Option<String>,
}

/// Site de démonstration créé à la première installation (D-215).
pub async fn demo_install() -> Res<Option<SiteSummary>> {
    call("demo_install", &NoArgs {}).await
}

/// Lit le catalogue des modèles de Revel en ligne et télécharge ce qui a changé.
pub async fn templates_sync() -> Res<TemplatesState> {
    call("templates_sync", &serde_json::json!({})).await
}

pub async fn site_templates(lang: &str) -> Res<Vec<revel_protocol::TemplateInfo>> {
    call("site_templates", &serde_json::json!({ "lang": lang })).await
}

/// Collections de contenus du site et leurs entrées.
pub async fn cms_collections(path: &str) -> Res<Vec<revel_protocol::CmsCollection>> {
    call("cms_collections", &PathArg { path }).await
}

pub async fn cms_folders(path: &str) -> Res<Vec<revel_protocol::CmsFolder>> {
    call("cms_folders", &PathArg { path }).await
}

/// Reprend le flux relié à une collection (D-167).
pub async fn feed_sync(path: &str, collection: &str) -> Res<revel_protocol::FeedSyncReport> {
    #[derive(serde::Serialize)]
    struct A<'a> {
        path: &'a str,
        collection: &'a str,
    }
    call("feed_sync", &A { path, collection }).await
}

/// Version de Revel, version du format des sites.
pub async fn app_info() -> Res<(String, u32)> {
    call("app_info", &serde_json::json!({})).await
}

/// Version plus récente publiée (6.6).
pub async fn update_check() -> Res<revel_protocol::UpdateCheck> {
    call("update_check", &serde_json::json!({})).await
}

/// Installe la version proposée et relance Revel.
pub async fn update_install() -> Res<()> {
    call("update_install", &serde_json::json!({})).await
}

/// Chemins des derniers dossiers déposés sur la fenêtre (Windows, D-122).
pub async fn dropped_paths() -> Res<Vec<String>> {
    call("dropped_paths", &serde_json::json!({})).await
}

/// Dossiers déposés retrouvés par leur nom dans les emplacements connus (D-122).
pub async fn find_dropped(names: &[String]) -> Res<Vec<String>> {
    call("find_dropped", &serde_json::json!({ "names": names })).await
}

/// Le dossier contient un site Revel.
pub async fn has_site(path: &str) -> Res<bool> {
    call("has_site", &PathArg { path }).await
}

pub async fn open_site(path: &str) -> Res<SiteSummary> {
    call("open_site", &PathArg { path }).await
}

/// Nature d'un dossier avant import (7.1, 7.2).
pub async fn probe_site(path: &str) -> Res<revel_protocol::ImportProbe> {
    call("probe_site", &PathArg { path }).await
}

/// Importe le site d'un dossier (Eleventy ou HTML statique).
pub async fn import_site(
    path: &str,
    options: &revel_protocol::ImportOptions,
    on: impl Fn(revel_protocol::ImportEvent) + 'static,
) -> Res<ImportResult> {
    call_with_channel(
        "import_site",
        &serde_json::json!({ "path": path, "options": options }),
        on,
    )
    .await
}

/// Lit le site publié à `url` et l'importe dans un nouveau dossier de `parent` (7.4).
pub async fn import_url(
    url: &str,
    parent: &str,
    lang: &str,
    on: impl Fn(revel_protocol::ImportEvent) + 'static,
) -> Res<ImportResult> {
    call_with_channel(
        "import_url",
        &serde_json::json!({ "url": url, "parent": parent, "lang": lang }),
        on,
    )
    .await
}

pub async fn import_cancel() -> Res<()> {
    call("import_cancel", &NoArgs {}).await
}

/// Ce que la construction d'un projet par Revel utilisera et téléchargera (D-88).
pub async fn project_build_plan(path: &str) -> Res<revel_protocol::BuildPlan> {
    call("project_build_plan", &PathArg { path }).await
}

/// Construit un projet puis importe le site produit (D-88).
pub async fn project_build_import(
    path: &str,
    parent: &str,
    lang: &str,
    on: impl Fn(revel_protocol::BuildProgress) + 'static,
) -> Res<ImportResult> {
    call_with_channel(
        "project_build_import",
        &serde_json::json!({ "path": path, "parent": parent, "lang": lang }),
        on,
    )
    .await
}

/// Adresses du site publié d'un projet, vérifiées en ligne.
pub async fn published_sites(path: &str, repo: Option<&str>) -> Res<Vec<String>> {
    call(
        "published_sites",
        &serde_json::json!({ "path": path, "repo": repo }),
    )
    .await
}

/// Outils de construction téléchargés (Réglages).
pub async fn build_tools() -> Res<revel_protocol::BuildTools> {
    call("build_tools", &NoArgs {}).await
}

pub async fn build_tool_remove(id: &str) -> Res<()> {
    call("build_tool_remove", &serde_json::json!({ "id": id })).await
}

pub async fn build_cache_clear() -> Res<()> {
    call("build_cache_clear", &NoArgs {}).await
}

/// Examine un fichier d'export WordPress (7.6).
pub async fn probe_wordpress(file: &str) -> Res<revel_protocol::WxrProbe> {
    call("probe_wordpress", &serde_json::json!({ "file": file })).await
}

pub async fn import_wordpress(
    file: &str,
    parent: &str,
    lang: &str,
    media: bool,
    on: impl Fn(revel_protocol::ImportEvent) + 'static,
) -> Res<ImportResult> {
    call_with_channel(
        "import_wordpress",
        &serde_json::json!({ "file": file, "parent": parent, "lang": lang, "media": media }),
        on,
    )
    .await
}

pub async fn figma_has_token() -> Res<bool> {
    call("figma_has_token", &NoArgs {}).await
}

pub async fn figma_forget_token() -> Res<()> {
    call("figma_forget_token", &NoArgs {}).await
}

/// Pages et cadres d'un fichier Figma (7.5) ; `token` : jeton saisi, gardé s'il est accepté.
pub async fn figma_read(url: &str, token: Option<&str>) -> Res<revel_protocol::FigmaFile> {
    call(
        "figma_read",
        &serde_json::json!({ "url": url, "token": token }),
    )
    .await
}

pub async fn import_figma(
    url: &str,
    frames: &[String],
    parent: &str,
    lang: &str,
    on: impl Fn(revel_protocol::ImportEvent) + 'static,
) -> Res<ImportResult> {
    call_with_channel(
        "import_figma",
        &serde_json::json!({ "url": url, "frames": frames, "parent": parent, "lang": lang }),
        on,
    )
    .await
}

/// Fenêtre « Enregistrer sous » : chemin choisi, `None` si annulé.
pub async fn pick_save(label: &str, ext: &str, default_name: &str) -> Res<Option<String>> {
    let v: serde_json::Value = call(
        "plugin:dialog|save",
        &serde_json::json!({ "options": {
            "defaultPath": default_name,
            "filters": [{ "name": label, "extensions": [ext] }],
        } }),
    )
    .await?;
    Ok(v.as_str().map(str::to_string))
}

/// Enregistre le site comme fichier de modèle léger (D-132).
pub async fn template_save(
    path: &str,
    share: &revel_protocol::TemplateShare,
    dest: &str,
) -> Res<revel_protocol::TemplateSaved> {
    call(
        "template_save",
        &serde_json::json!({ "path": path, "share": share, "dest": dest }),
    )
    .await
}

/// Description d'un fichier de modèle.
pub async fn template_file_info(file: &str) -> Res<revel_protocol::TemplateInfo> {
    call("template_file_info", &serde_json::json!({ "file": file })).await
}

/// Pages et composants d'une source d'import (D-206).
pub async fn import_list(
    path: &str,
    source: &revel_protocol::ImportSource,
) -> Res<revel_protocol::ImportList> {
    call(
        "import_list",
        &serde_json::json!({ "path": path, "source": source }),
    )
    .await
}

/// Ce qu'un import ajoutera (D-206).
pub async fn import_plan(
    path: &str,
    source: &revel_protocol::ImportSource,
    choice: &revel_protocol::ImportChoice,
) -> Res<revel_protocol::ImportPlan> {
    call(
        "import_plan",
        &serde_json::json!({ "path": path, "source": source, "choice": choice }),
    )
    .await
}

/// Import des pages et composants choisis (D-206).
pub async fn import_apply(
    path: &str,
    source: &revel_protocol::ImportSource,
    choice: &revel_protocol::ImportChoice,
) -> Res<(revel_edit::EditState, revel_protocol::ImportPlan)> {
    call(
        "import_apply",
        &serde_json::json!({ "path": path, "source": source, "choice": choice }),
    )
    .await
}

/// Export de composants dans un fichier `.revel-component` (D-206) ; chemin écrit.
pub async fn export_components(path: &str, ids: &[String], dest: &str) -> Res<String> {
    call(
        "export_components",
        &serde_json::json!({ "path": path, "ids": ids, "dest": dest }),
    )
    .await
}

/// Noms des icônes d'une bibliothèque en ligne (D-205), gardés sur l'ordinateur.
pub async fn icon_library(
    library: &revel_protocol::IconLibrary,
    refresh: bool,
) -> Res<revel_protocol::IconIndex> {
    call(
        "icon_library",
        &serde_json::json!({ "library": library, "refresh": refresh }),
    )
    .await
}

/// Dessins des icônes affichées d'une bibliothèque en ligne (D-205).
pub async fn icon_drawings(
    library: &revel_protocol::IconLibrary,
    names: &[String],
) -> Res<Vec<revel_protocol::IconDrawing>> {
    call(
        "icon_drawings",
        &serde_json::json!({ "library": library, "names": names }),
    )
    .await
}

/// Modèles d'un catalogue GitHub.
pub async fn template_catalog(repo: &str) -> Res<Vec<revel_protocol::TemplateInfo>> {
    call("template_catalog", &serde_json::json!({ "repo": repo })).await
}

/// Envoie le site comme modèle complet dans un catalogue GitHub.
pub async fn template_publish(
    path: &str,
    repo: &str,
    share: &revel_protocol::TemplateShare,
) -> Res<revel_protocol::TemplatePublished> {
    call(
        "template_publish",
        &serde_json::json!({ "path": path, "repo": repo, "share": share }),
    )
    .await
}

/// Crée un catalogue de modèles sur le compte GitHub connecté (`propriétaire/nom`).
pub async fn template_catalog_create(name: &str) -> Res<String> {
    call(
        "template_catalog_create",
        &serde_json::json!({ "name": name }),
    )
    .await
}

/// Choix de fichiers (`exts` : extensions acceptées, sans point).
pub async fn pick_files(label: &str, exts: &[&str], multiple: bool) -> Res<Vec<String>> {
    let v: serde_json::Value = call(
        "plugin:dialog|open",
        &serde_json::json!({ "options": {
            "directory": false,
            "multiple": multiple,
            "filters": [{ "name": label, "extensions": exts }],
        } }),
    )
    .await?;
    Ok(match v {
        serde_json::Value::String(s) => vec![s],
        serde_json::Value::Array(a) => a
            .into_iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    })
}

/// Copie un dépôt Git dans un nouveau dossier de `parent`.
pub async fn git_clone(
    url: &str,
    parent: &str,
    on: impl Fn(revel_protocol::CloneEvent) + 'static,
) -> Res<revel_protocol::ClonedRepo> {
    call_with_channel(
        "git_clone",
        &serde_json::json!({ "url": url, "parent": parent }),
        on,
    )
    .await
}

pub async fn git_clone_cancel() -> Res<()> {
    call("git_clone_cancel", &NoArgs {}).await
}

/// Retire une copie de dépôt pas importée.
pub async fn discard_clone(path: &str) -> Res<()> {
    call("discard_clone", &PathArg { path }).await
}

/// Exporte le site dans un nouveau dossier de `parent` ; renvoie ce dossier.
pub async fn export(
    path: &str,
    environment: &str,
    images: bool,
    parent: &str,
    on: impl Fn(BuildEvent) + 'static,
) -> Res<String> {
    #[derive(Serialize)]
    struct A<'a> {
        path: &'a str,
        environment: &'a str,
        images: bool,
        parent: &'a str,
    }
    call_with_channel::<_, String, _>(
        "export_site",
        &A {
            path,
            environment,
            images,
            parent,
        },
        on,
    )
    .await
}

/// Aperçu du site (pages rendues à la demande), à partir de `page`.
pub async fn preview(path: &str, environment: &str, page: Option<&str>) -> Res<String> {
    #[derive(Serialize)]
    struct A<'a> {
        path: &'a str,
        environment: &'a str,
        page: Option<&'a str>,
    }
    call(
        "open_preview",
        &A {
            path,
            environment,
            page,
        },
    )
    .await
}

/// Adresse de l'aperçu du site, pour l'afficher dans l'espace de travail.
pub async fn preview_url(path: &str, environment: &str) -> Res<String> {
    #[derive(Serialize)]
    struct A<'a> {
        path: &'a str,
        environment: &'a str,
    }
    call("preview_url", &A { path, environment }).await
}

/// Montre un dossier dans l'explorateur du système.
pub async fn reveal(path: &str) -> Res<()> {
    call("reveal_path", &PathArg { path }).await
}

pub async fn profiles(site: &str) -> Res<Vec<(HostingProfile, bool)>> {
    #[derive(Serialize)]
    struct A<'a> {
        site: &'a str,
    }
    call("list_profiles", &A { site }).await
}

pub async fn save_profile(
    site: &str,
    profile: &HostingProfile,
    password: Option<String>,
) -> Res<HostingProfile> {
    #[derive(Serialize)]
    struct A<'a> {
        site: &'a str,
        profile: &'a HostingProfile,
        password: Option<String>,
    }
    call(
        "save_profile",
        &A {
            site,
            profile,
            password,
        },
    )
    .await
}

pub async fn delete_profile(site: &str, id: &str) -> Res<()> {
    #[derive(Serialize)]
    struct A<'a> {
        site: &'a str,
        id: &'a str,
    }
    call("delete_profile", &A { site, id }).await
}

/// Publication (ou vérification, `dry_run`) ; `skip_checks` : « Publier quand même » (5.4).
pub async fn deploy(
    site: &str,
    profile_id: &str,
    dry_run: bool,
    skip_checks: bool,
    on: impl Fn(DeployEvent) + 'static,
) -> Res<()> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct A<'a> {
        site: &'a str,
        profile_id: &'a str,
        dry_run: bool,
        skip_checks: bool,
    }
    call_with_channel::<_, (), _>(
        "deploy",
        &A {
            site,
            profile_id,
            dry_run,
            skip_checks,
        },
        on,
    )
    .await
}

/// Connexion d'essai à un hébergement SFTP avant de l'enregistrer (5.3) ; `password` : saisi.
pub async fn hosting_probe(
    site: &str,
    profile: &HostingProfile,
    password: Option<String>,
) -> Res<revel_protocol::HostProbe> {
    #[derive(Serialize)]
    struct A<'a> {
        site: &'a str,
        profile: &'a HostingProfile,
        password: Option<String>,
    }
    call(
        "hosting_probe",
        &A {
            site,
            profile,
            password,
        },
    )
    .await
}

/// Destinations de publication du site : dernière publication, pages modifiées depuis (5.1).
pub async fn publish_state(path: &str) -> Res<Vec<revel_protocol::PublishDestination>> {
    call("publish_state", &PathArg { path }).await
}

/// Republie la version précédente d'un hébergement (5.5).
pub async fn rollback(site: &str, profile_id: &str, on: impl Fn(DeployEvent) + 'static) -> Res<()> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct A<'a> {
        site: &'a str,
        profile_id: &'a str,
    }
    call_with_channel::<_, (), _>("rollback", &A { site, profile_id }, on).await
}

/// Vérifie qu'un domaine mène au site publié sur un hébergement (5.7).
/// Vérifie des adresses d'autres sites (D-107) ; `mode` : `cached` (résultats gardés),
/// `stale` (plus vieux qu'un jour), `all`.
pub async fn links_check(
    site: &str,
    urls: &[String],
    mode: &str,
) -> Res<Vec<Option<revel_protocol::LinkCheck>>> {
    #[derive(Serialize)]
    struct A<'a> {
        site: &'a str,
        urls: &'a [String],
        mode: &'a str,
    }
    call("links_check", &A { site, urls, mode }).await
}

pub async fn domain_check(
    site: &str,
    profile_id: &str,
    domain: &str,
) -> Res<revel_protocol::DomainStatus> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct A<'a> {
        site: &'a str,
        profile_id: &'a str,
        domain: &'a str,
    }
    call(
        "domain_check",
        &A {
            site,
            profile_id,
            domain,
        },
    )
    .await
}

/// Compte GitHub connecté (identifiant).
pub async fn github_account() -> Res<Option<String>> {
    call("github_account", &NoArgs {}).await
}

/// Connexion à GitHub (autorisation par code) ; renvoie l'identifiant du compte.
pub async fn github_connect(on: impl Fn(GithubEvent) + 'static) -> Res<String> {
    call_with_channel("github_connect", &NoArgs {}, on).await
}

/// Versions du site (3.10) ; `None` : versions pas encore activées.
/// Réglages lisibles (3.12) : valeurs et libellés des chemins de données, contenus proposés.
pub async fn readable_data(
    path: &str,
    paths: &[Vec<String>],
    collections: &[String],
) -> Res<revel_protocol::ReadableData> {
    call(
        "readable_data",
        &serde_json::json!({ "path": path, "paths": paths, "collections": collections }),
    )
    .await
}

pub async fn versions_status(path: &str) -> Res<Option<revel_protocol::VersionsStatus>> {
    call("versions_status", &serde_json::json!({ "path": path })).await
}

pub async fn versions_init(path: &str, message: &str) -> Res<revel_protocol::VersionInfo> {
    call(
        "versions_init",
        &serde_json::json!({ "path": path, "message": message }),
    )
    .await
}

pub async fn versions_list(path: &str, limit: usize) -> Res<Vec<revel_protocol::VersionInfo>> {
    call(
        "versions_list",
        &serde_json::json!({ "path": path, "limit": limit }),
    )
    .await
}

pub async fn versions_save(path: &str, message: &str) -> Res<Option<revel_protocol::VersionInfo>> {
    call(
        "versions_save",
        &serde_json::json!({ "path": path, "message": message }),
    )
    .await
}

/// Fichiers changés : par une version (`of_version`), ou depuis une version (ou la dernière).
pub async fn versions_changes(
    path: &str,
    id: Option<&str>,
    of_version: bool,
) -> Res<Vec<revel_protocol::FileChange>> {
    call(
        "versions_changes",
        &serde_json::json!({ "path": path, "id": id, "ofVersion": of_version }),
    )
    .await
}

pub async fn versions_summary(
    path: &str,
    id: Option<&str>,
    of_version: bool,
) -> Res<revel_protocol::VersionSummary> {
    call(
        "versions_summary",
        &serde_json::json!({ "path": path, "id": id, "ofVersion": of_version }),
    )
    .await
}

pub async fn versions_diff(
    path: &str,
    id: Option<&str>,
    of_version: bool,
    file: &str,
) -> Res<Option<Vec<revel_protocol::DiffLine>>> {
    call(
        "versions_diff",
        &serde_json::json!({ "path": path, "id": id, "ofVersion": of_version, "file": file }),
    )
    .await
}

pub async fn versions_restore(
    path: &str,
    id: &str,
    before: &str,
    message: &str,
) -> Res<Option<revel_protocol::VersionInfo>> {
    call(
        "versions_restore",
        &serde_json::json!({ "path": path, "id": id, "before": before, "message": message }),
    )
    .await
}

pub async fn versions_sync(
    path: &str,
    message: &str,
    merge: &str,
) -> Res<revel_protocol::SyncInfo> {
    call(
        "versions_sync",
        &serde_json::json!({ "path": path, "message": message, "merge": merge }),
    )
    .await
}

/// Le dépôt commun a une version que le site n'a pas (D-108).
pub async fn versions_incoming(path: &str) -> Res<bool> {
    call("versions_incoming", &serde_json::json!({ "path": path })).await
}

/// Reçoit les versions du dépôt commun sans en enregistrer, envoie celles enregistrées (D-108).
pub async fn versions_receive(path: &str, merge: &str) -> Res<revel_protocol::ReceiveInfo> {
    call(
        "versions_receive",
        &serde_json::json!({ "path": path, "merge": merge }),
    )
    .await
}

/// Sites Revel des dépôts GitHub du compte connecté (D-127).
pub async fn github_sites() -> Res<Vec<revel_protocol::GithubSite>> {
    call("github_sites", &NoArgs {}).await
}

/// Met à jour toutes les copies de sites GitHub de cet ordinateur (D-127).
pub async fn github_sync_all(merge: &str) -> Res<revel_protocol::GithubSyncReport> {
    call("github_sync_all", &serde_json::json!({ "merge": merge })).await
}

pub async fn versions_resolve(
    path: &str,
    keep_ours: bool,
    message: &str,
) -> Res<revel_protocol::SyncInfo> {
    call(
        "versions_resolve",
        &serde_json::json!({ "path": path, "keepOurs": keep_ours, "message": message }),
    )
    .await
}

/// Endroits modifiés des deux côtés choisis un par un (`fichier#chemin` → ma version), autres
/// fichiers selon `keep_ours` (D-89).
pub async fn versions_resolve_items(
    path: &str,
    keep_ours: bool,
    items: &[(String, bool)],
    message: &str,
) -> Res<revel_protocol::SyncInfo> {
    call(
        "versions_resolve_items",
        &serde_json::json!({ "path": path, "keepOurs": keep_ours, "items": items, "message": message }),
    )
    .await
}

pub async fn versions_set_remote(path: &str, url: &str) -> Res<()> {
    call(
        "versions_set_remote",
        &serde_json::json!({ "path": path, "url": url }),
    )
    .await
}

/// Polices du site.
pub async fn fonts(path: &str) -> Res<Vec<revel_protocol::FontFamily>> {
    call("fonts", &serde_json::json!({ "path": path })).await
}

/// Catalogue de Google Fonts.
pub async fn fonts_google() -> Res<Vec<revel_protocol::GoogleFont>> {
    call("fonts_google", &NoArgs {}).await
}

pub async fn fonts_add_google(
    path: &str,
    family: &str,
    variants: &[String],
) -> Res<revel_edit::EditState> {
    call(
        "fonts_add_google",
        &serde_json::json!({ "path": path, "family": family, "variants": variants }),
    )
    .await
}

pub async fn fonts_add_files(
    path: &str,
    family: &str,
    files: &[revel_protocol::FontUpload],
) -> Res<revel_edit::EditState> {
    call(
        "fonts_add_files",
        &serde_json::json!({ "path": path, "family": family, "files": files }),
    )
    .await
}

pub async fn fonts_remove(path: &str, family: &str) -> Res<revel_edit::EditState> {
    call(
        "fonts_remove",
        &serde_json::json!({ "path": path, "family": family }),
    )
    .await
}

/// Langues de traduction automatique (livrées, téléchargées, à télécharger).
pub async fn translate_packs() -> Res<Vec<revel_protocol::TranslatePack>> {
    call("translate_packs", &NoArgs {}).await
}

/// Télécharge une langue de traduction ; `on` reçoit l'avancement.
pub async fn translate_install(
    code: &str,
    on: impl Fn(revel_protocol::TranslateEvent) + 'static,
) -> Res<()> {
    call_with_channel(
        "translate_install",
        &serde_json::json!({ "code": code }),
        on,
    )
    .await
}

pub async fn translate_install_cancel() -> Res<()> {
    call("translate_install_cancel", &NoArgs {}).await
}

/// Retire une langue de traduction téléchargée.
pub async fn translate_remove(code: &str) -> Res<()> {
    call("translate_remove", &serde_json::json!({ "code": code })).await
}

pub async fn github_cancel() -> Res<()> {
    call("github_cancel", &NoArgs {}).await
}

pub async fn github_disconnect() -> Res<()> {
    call("github_disconnect", &NoArgs {}).await
}

/// Ouvre une adresse dans le navigateur.
pub async fn open_external(url: &str) -> Res<()> {
    #[derive(Serialize)]
    struct A<'a> {
        url: &'a str,
    }
    call("open_external", &A { url }).await
}

/// Copie un texte dans le presse-papiers (sans effet si le système le refuse).
pub fn copy_text(text: &str) {
    let nav = Reflect::get(&web_window(), &"navigator".into()).ok();
    let clip = nav.and_then(|n| Reflect::get(&n, &"clipboard".into()).ok());
    if let Some(c) = clip.filter(|c| !c.is_undefined())
        && let Ok(f) = Reflect::get(&c, &"writeText".into())
        && let Ok(f) = f.dyn_into::<Function>()
    {
        let _ = f.call1(&c, &JsValue::from_str(text));
    }
}

// ------------------------------------------------------------------ éditeur (étape 2)

/// Ouvre un site pour l'édition : document et état de l'historique.
pub async fn edit_open(path: &str) -> Res<revel_edit::Opened> {
    call("edit_open", &PathArg { path }).await
}

/// Applique une commande ; `coalesce` : saisie continue fusionnée dans l'historique.
pub async fn edit_apply(
    path: &str,
    command: &revel_edit::Command,
    coalesce: bool,
) -> Res<revel_edit::EditState> {
    #[derive(Serialize)]
    struct A<'a> {
        path: &'a str,
        command: &'a revel_edit::Command,
        coalesce: bool,
    }
    call(
        "edit_apply",
        &A {
            path,
            command,
            coalesce,
        },
    )
    .await
}

/// Termine une saisie continue (la commande suivante ouvre une nouvelle étape).
#[allow(dead_code)] // panneaux des étapes 2.4 à 2.7
pub async fn edit_seal(path: &str) -> Res<()> {
    call("edit_seal", &PathArg { path }).await
}

/// Mise à plat des styles (D-157) : commande à appliquer et bilan.
pub async fn edit_flatten_plan(path: &str) -> Res<revel_edit::styleaudit::FlattenPlan> {
    call("edit_flatten_plan", &PathArg { path }).await
}

pub async fn edit_undo(path: &str) -> Res<revel_edit::EditState> {
    call("edit_undo", &PathArg { path }).await
}

pub async fn edit_redo(path: &str) -> Res<revel_edit::EditState> {
    call("edit_redo", &PathArg { path }).await
}

/// Importe un média dans le dossier des médias du site.
pub async fn edit_import_media(
    path: &str,
    name: &str,
    data: &[u8],
) -> Res<revel_protocol::MediaFile> {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.encode(data);
    call(
        "edit_import_media",
        &serde_json::json!({ "path": path, "name": name, "data": data }),
    )
    .await
}

/// Remplace le contenu d'un média (même adresse).
pub async fn edit_replace_media(
    path: &str,
    url: &str,
    name: &str,
    data: &[u8],
) -> Res<revel_protocol::MediaFile> {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.encode(data);
    call(
        "edit_replace_media",
        &serde_json::json!({ "path": path, "url": url, "name": name, "data": data }),
    )
    .await
}

/// Supprime des médias du site (fichiers déplacés dans sa corbeille) ; rend leur nombre.
pub async fn edit_delete_media(path: &str, urls: &[String]) -> Res<usize> {
    call(
        "edit_delete_media",
        &serde_json::json!({ "path": path, "urls": urls }),
    )
    .await
}

/// Commande d'une opération faite par lots (traduction automatique) : les commandes d'un même
/// `group` envoyées à la suite forment une seule étape d'annulation.
pub async fn edit_apply_group(
    path: &str,
    command: &revel_edit::Command,
    group: &str,
) -> Res<revel_edit::EditState> {
    #[derive(Serialize)]
    struct A<'a> {
        path: &'a str,
        command: &'a revel_edit::Command,
        coalesce: bool,
        group: &'a str,
    }
    call(
        "edit_apply",
        &A {
            path,
            command,
            coalesce: false,
            group,
        },
    )
    .await
}

/// Traduction automatique possible d'une langue vers une autre (modèles livrés, D-36).
pub async fn translate_can(from: &str, to: &str) -> bool {
    call(
        "translate_can",
        &serde_json::json!({ "from": from, "to": to }),
    )
    .await
    .unwrap_or(false)
}

/// Traduction automatique hors ligne d'un lot de textes.
pub async fn translate(
    from: &str,
    to: &str,
    items: &[revel_protocol::TranslateItem],
    keep: &[String],
) -> Res<Vec<String>> {
    call(
        "translate",
        &serde_json::json!({ "from": from, "to": to, "items": items, "keep": keep }),
    )
    .await
}

/// Textes des fichiers de données à traduire dans une autre langue (vue Localisation).
pub async fn edit_locale_data(path: &str, code: &str) -> Res<Vec<revel_edit::locale::DataText>> {
    // Chemins mêlant clés et positions (énumération sans étiquette) : relus depuis le JSON, les
    // nombres JavaScript n'étant pas reconnus comme positions par `serde_wasm_bindgen`.
    let v = tauri_invoke(
        "edit_locale_data",
        to_js(&serde_json::json!({ "path": path, "code": code })),
    )
    .await?;
    let text = js_sys::JSON::stringify(&v)
        .ok()
        .and_then(|s| s.as_string())
        .unwrap_or_default();
    serde_json::from_str(&text).map_err(|e| Failure::detail(e.to_string()))
}

/// Médias du site ouvert dans l'éditeur.
/// Images en ligne du site (adresses, D-128).
pub async fn media_online(path: &str) -> Res<Vec<String>> {
    call("media_online", &PathArg { path }).await
}

/// Résultat de « Copier les images dans le site » (le nombre d'images copiées n'est pas montré :
/// le bandeau se retire).
#[derive(Deserialize)]
pub struct Localized {
    pub state: revel_edit::EditState,
}

/// Copie les images en ligne dans les médias du site (une étape d'annulation).
pub async fn media_localize(path: &str) -> Res<Localized> {
    call("media_localize", &PathArg { path }).await
}

pub async fn edit_media(path: &str) -> Res<Vec<revel_protocol::MediaFile>> {
    call("edit_media", &PathArg { path }).await
}

/// Format d'une vidéo ou d'un son du site (conteneur, codecs, D-222).
pub async fn media_format(path: &str, url: &str) -> Res<Option<revel_protocol::MediaFormat>> {
    #[derive(Serialize)]
    struct A<'a> {
        path: &'a str,
        url: &'a str,
    }
    call("media_format", &A { path, url }).await
}

/// Pages HTML du site (pages fixes et contenus).
pub async fn edit_pages(path: &str) -> Res<Vec<revel_protocol::EditorPageInfo>> {
    call("edit_pages", &PathArg { path }).await
}

/// Affiche le site dans le canevas ; renvoie l'adresse de base du protocole.
pub async fn canvas_open(path: &str, scripts: bool) -> Res<String> {
    #[derive(Serialize)]
    struct A<'a> {
        path: &'a str,
        scripts: bool,
    }
    call("canvas_open", &A { path, scripts }).await
}

/// Empreinte du site ouvert (révision de la session, fichiers modifiés hors de Revel).
pub async fn edit_stamp(path: &str) -> Res<revel_edit::EditStamp> {
    call("edit_stamp", &PathArg { path }).await
}

/// Serveur des assistants IA : réglages et état.
pub async fn mcp_status() -> Res<revel_protocol::McpStatus> {
    call("mcp_status", &NoArgs {}).await
}

#[derive(Serialize)]
struct McpSetArgs {
    enabled: bool,
    port: u16,
}

/// Active ou désactive le serveur des assistants, change son port.
pub async fn mcp_set(enabled: bool, port: u16) -> Res<revel_protocol::McpStatus> {
    call("mcp_set", &McpSetArgs { enabled, port }).await
}

/// Nouvelle clé d'accès du serveur des assistants.
pub async fn mcp_new_token() -> Res<revel_protocol::McpStatus> {
    call("mcp_new_token", &NoArgs {}).await
}

/// Dernières modifications faites par les assistants.
pub async fn mcp_activity() -> Res<Vec<revel_protocol::McpActivity>> {
    call("mcp_activity", &NoArgs {}).await
}

/// Site à ouvrir dans l'éditeur au démarrage (argument `--open` ou variable `REVEL_OPEN`).
pub async fn startup_site() -> Res<Option<String>> {
    call("startup_site", &NoArgs {}).await
}
