//! Aperçus du référencement (D-217) : résultat de Google (icône du site, nom, adresse, titre,
//! description ; ordinateur ou téléphone) et lien partagé (image, domaine, titre, description),
//! dans les réglages d'une page et en tête de Paramètres › SEO. Les valeurs sont celles que la
//! génération écrit : titre suivi du nom du site s'il ne le porte pas déjà, description et image
//! de la page, sinon celles du site.

use crate::{Ui, icons};
use leptos::prelude::*;

/// Longueurs au-delà desquelles Google coupe (environ 600 px pour le titre).
pub const TITLE_MAX: usize = 60;
pub const DESC_MAX: usize = 155;

/// Ce que montrent les aperçus.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SeoData {
    /// Icône du site (adresse prête à afficher).
    pub favicon: Option<String>,
    pub site: String,
    pub url: String,
    pub title: String,
    pub description: String,
    /// Image de partage (adresse prête à afficher).
    pub image: Option<String>,
}

/// Titre écrit dans la page : celui de la page, suivi du nom du site quand il est réglé et que
/// le titre ne le porte pas déjà (comme `revel-render`).
pub fn full_title(title: &str, site_title: Option<&str>) -> String {
    let t = title.trim();
    match site_title.map(str::trim).filter(|s| !s.is_empty()) {
        Some(st) if t.is_empty() => st.to_string(),
        Some(st) if !t.to_lowercase().contains(&st.to_lowercase()) => format!("{t} | {st}"),
        _ => t.to_string(),
    }
}

/// Valeurs d'une page : titre, description et image propres, sinon celles du site ; `None` pour
/// l'image si ni la page ni le site n'en ont.
pub fn page_data(
    doc: Option<&revel_model::Site>,
    base: &str,
    path: &str,
    title: &str,
    description: &str,
    image: &str,
) -> SeoData {
    let Some(d) = doc else {
        return SeoData::default();
    };
    let seo = &d.settings.seo;
    let thumb = |u: &str| crate::library::thumb_src(base, u);
    let url = format!(
        "{}{}",
        d.base_url
            .as_deref()
            .unwrap_or_default()
            .trim_end_matches('/'),
        path
    );
    let image = Some(image.trim())
        .filter(|i| !i.is_empty())
        .map(str::to_string)
        .or_else(|| seo.share_image.clone())
        .filter(|i| !i.trim().is_empty());
    let favicon = seo
        .favicon_png
        .clone()
        .or_else(|| seo.favicon.clone())
        .filter(|f| !f.trim().is_empty());
    SeoData {
        favicon: favicon.as_deref().map(thumb),
        site: seo
            .site_title
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| d.name.clone()),
        url,
        title: full_title(title, seo.site_title.as_deref()),
        description: Some(description.trim())
            .filter(|t| !t.is_empty())
            .map(str::to_string)
            .or_else(|| seo.description.clone().filter(|t| !t.trim().is_empty()))
            // Description des informations du site (`site.description`), comme la génération.
            .or_else(|| {
                d.data
                    .get("site")
                    .and_then(|s| s.get("description"))
                    .and_then(|v| v.as_str())
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
            })
            .unwrap_or_default(),
        image: image.as_deref().map(|i| {
            if i.starts_with("http") {
                i.to_string()
            } else {
                thumb(i)
            }
        }),
    }
}

/// Titre, description et image propres d'une page (variable `seo` de la page) ; titre par
/// défaut : son nom, sinon la fin de son adresse.
pub fn page_seo(p: &revel_model::Page) -> (String, String, String) {
    let get = |k: &str| {
        p.props
            .get("seo")
            .and_then(|v| v.get(k))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let mut title = get("title");
    if title.trim().is_empty() {
        title = p.name.clone().unwrap_or_else(|| {
            let last = p
                .path
                .trim_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or_default();
            crate::names::humanize(last)
        });
    }
    // Description écrite dans les données de la page (`description`), comme la génération.
    let mut description = get("description");
    if description.trim().is_empty() {
        description = p
            .props
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
    }
    (title, description, get("image"))
}

/// Adresse montrée par Google : domaine puis chemin en « › ».
/// Domaine montré tant que l'adresse publique du site n'est pas réglée.
const NO_HOST: &str = "example.com";

fn breadcrumb(url: &str) -> String {
    let rest = url
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let mut parts = rest.split('/').filter(|p| !p.is_empty());
    // Adresse publique pas encore réglée : domaine d'exemple (montré estompé).
    let host = parts.next().unwrap_or(NO_HOST);
    let path: Vec<&str> = parts.collect();
    if path.is_empty() {
        format!("https://{host}")
    } else {
        format!("https://{host} › {}", path.join(" › "))
    }
}

/// Résultat de Google.
fn google(ui: Ui, d: SeoData, phone: bool) -> AnyView {
    let empty_desc = d.description.trim().is_empty();
    let no_host = !d.url.contains("://");
    view! {
        <div class="seo-google" class:is-phone=phone aria-label=ui.t("seo-preview-google")>
            <div class="seo-g-site">
                <span class="seo-g-fav">
                    {match d.favicon {
                        Some(f) => view! { <img src=f alt=""/> }.into_any(),
                        None => view! { <span class="seo-g-fav-empty">{icons::globe()}</span> }.into_any(),
                    }}
                </span>
                <span class="seo-g-who">
                    <span class="seo-g-name">{d.site.clone()}</span>
                    <span class="seo-g-url" class:is-empty=no_host title=no_host.then(|| ui.tx("seo-preview-no-url", &[]))>{breadcrumb(&d.url)}</span>
                </span>
            </div>
            <span class="seo-g-title">{d.title.clone()}</span>
            <span class="seo-g-desc" class:is-empty=empty_desc>
                {if empty_desc { ui.now("seo-preview-no-desc", &[]) } else { d.description.clone() }}
            </span>
        </div>
    }
    .into_any()
}

/// Lien partagé (réseaux sociaux, messageries).
fn shared(ui: Ui, d: SeoData) -> AnyView {
    let host = d
        .url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or_default()
        .to_string();
    let no_host = host.is_empty();
    let host = if no_host { NO_HOST.to_string() } else { host };
    view! {
        <div class="seo-og" aria-label=ui.t("seo-preview-shared")>
            {match d.image {
                Some(i) => view! { <div class="seo-og-image" style=format!("background-image:url(\"{}\")", i.replace('"', "%22"))></div> }.into_any(),
                None => view! { <div class="seo-og-image is-empty" title=ui.t("seo-preview-no-image")>{icons::image()}</div> }.into_any(),
            }}
            <div class="seo-og-text">
                <span class="seo-og-domain" class:is-empty=no_host title=no_host.then(|| ui.tx("seo-preview-no-url", &[]))>{host}</span>
                <span class="seo-og-title">{d.title.clone()}</span>
                <span class="seo-og-desc">{d.description.clone()}</span>
            </div>
        </div>
    }
    .into_any()
}

/// Aperçus : choix Google / lien partagé (côte à côte quand `wide`) et ordinateur / téléphone.
#[component]
pub fn SeoPreview(data: Signal<SeoData>, #[prop(optional)] wide: bool) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let which = RwSignal::new("google");
    let phone = RwSignal::new(false);
    let device = move || {
        view! {
            <div class="seg seg--small seo-device" role="radiogroup" aria-label=ui.t("seo-preview-device")>
                <button role="radio" class:is-on=move || !phone.get() aria-checked=move || (!phone.get()).to_string()
                    title=ui.t("seo-preview-desktop") aria-label=ui.t("seo-preview-desktop") on:click=move |_| phone.set(false)>{icons::desktop()}</button>
                <button role="radio" class:is-on=move || phone.get() aria-checked=move || phone.get().to_string()
                    title=ui.t("seo-preview-phone") aria-label=ui.t("seo-preview-phone") on:click=move |_| phone.set(true)>{icons::mobile()}</button>
            </div>
        }
    };
    if wide {
        return view! {
            <div class="seo-preview is-wide">
                <div class="seo-preview-head">{device()}</div>
                <div class="seo-preview-grid">
                    {move || google(ui, data.get(), phone.get())}
                    {move || shared(ui, data.get())}
                </div>
            </div>
        }
        .into_any();
    }
    view! {
        <div class="seo-preview">
            <div class="seo-preview-head">
                <div class="seg seg--small seo-which" role="radiogroup" aria-label=ui.t("seo-preview")>
                    {[("google", "seo-preview-google"), ("shared", "seo-preview-shared")].into_iter().map(|(v, k)| view! {
                        <button role="radio" data-preview=v class:is-on=move || which.get() == v aria-checked=move || (which.get() == v).to_string()
                            on:click=move |_| which.set(v)><span>{ui.t(k)}</span></button>
                    }).collect_view()}
                </div>
                <Show when=move || which.get() == "google">{device()}</Show>
            </div>
            {move || if which.get() == "google" { google(ui, data.get(), phone.get()) } else { shared(ui, data.get()) }}
        </div>
    }
    .into_any()
}

/// Longueur d'un texte de référencement et la limite au-delà de laquelle Google coupe.
#[component]
pub fn SeoLength(text: Signal<String>, max: usize) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let n = Signal::derive(move || text.with(|t| t.trim().chars().count()));
    let long = Signal::derive(move || n.get() > max);
    view! {
        <span class="seo-len" class:is-long=long
            title=move || ui.tx(if max == TITLE_MAX { "seo-len-title-help" } else { "seo-len-desc-help" }, &[("max", max.to_string())])>
            {move || format!("{} / {max}", n.get())}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titre_complet_comme_la_generation() {
        assert_eq!(full_title("Contact", Some("Atelier")), "Contact | Atelier");
        assert_eq!(
            full_title("MATV — Portfolio", Some("MATV")),
            "MATV — Portfolio"
        );
        assert_eq!(full_title("", Some("Atelier")), "Atelier");
        assert_eq!(full_title("Contact", None), "Contact");
        assert_eq!(
            breadcrumb("https://portfolio.example/"),
            "https://portfolio.example"
        );
        assert_eq!(
            breadcrumb("https://portfolio.example/projects/cera/"),
            "https://portfolio.example › projects › cera"
        );
    }
}
