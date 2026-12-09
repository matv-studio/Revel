//! Éléments d'un défilement, d'un carrousel ou d'un diaporama (D-123), liens d'une barre de
//! navigation, réglés depuis l'onglet Styles de l'élément qui les contient, dans la liste
//! d'éléments unique (D-211) : vignette, nom et dimensions de chaque image (adresse d'un lien,
//! modifiable sur place) ; remplacer l'image, dupliquer, retirer, glisser ; « Ajouter une image »
//! copie le dernier élément avec l'image choisie. Clic sur un élément : il est choisi dans la page.

use crate::editor::{Ed, Selection};
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::canvas::{literal, quote};
use revel_edit::{Branch, Command, Parent, Target};
use revel_model::Node;

/// Élément de la suite : identifiant, balise, image (adresse), nom affiché (vide : « Élément n »).
#[derive(Clone, PartialEq)]
struct Item {
    id: String,
    tag: String,
    /// Adresse de l'image (vide : pas encore choisie).
    src: Option<String>,
    /// L'élément a une image (à remplacer).
    img: bool,
    name: String,
    /// Destination du lien (liste de liens) : adresse écrite, sinon vide.
    href: String,
    /// Élément texte d'un défilement (D-217) : son nom est son texte, modifié sur place.
    text: bool,
    /// Icône (`svg` à `data-icon`).
    icon: bool,
}

/// Identifiant du premier lien d'un élément (lui-même compris).
fn first_link_id(n: &Node) -> Option<String> {
    if let Node::Element { tag, id, .. } = n
        && tag == "a"
    {
        return id.clone();
    }
    revel_model::ids::child_lists(n)
        .into_iter()
        .flat_map(|l| l.iter())
        .find_map(first_link_id)
}

/// Destination du premier lien d'un élément (lui-même compris).
fn first_href(n: &Node) -> Option<String> {
    if let Node::Element { tag, attrs, .. } = n
        && tag == "a"
    {
        return attrs
            .iter()
            .find(|a| a.name == "href")
            .and_then(|a| a.value.clone());
    }
    revel_model::ids::child_lists(n)
        .into_iter()
        .flat_map(|l| l.iter())
        .find_map(first_href)
}

fn items_of(n: &Node) -> Vec<Item> {
    let Some(kids) = revel_model::ids::child_lists(n).into_iter().next() else {
        return Vec::new();
    };
    kids.iter()
        // Séparateur d'un défilement (D-217) : réglé à part, pas un élément de la suite.
        .filter(|k| !revel_model::is_separator(k))
        .filter_map(|k| {
            let id = revel_model::ids::node_id(k)?.to_string();
            let tag = match k {
                Node::Element { tag, .. } => tag.clone(),
                Node::Image(_) => "img".into(),
                Node::Use { .. } => String::new(),
                _ => return None,
            };
            let img = revel_edit::make::first_image(k);
            // Image écrite en balise (`<img draggable="false">` d'un modèle) : son adresse aussi.
            let raw_img = match k {
                Node::Element { tag, attrs, .. } if tag.eq_ignore_ascii_case("img") => Some(attrs),
                _ => None,
            };
            let attr_of = |n: &str| {
                raw_img.and_then(|a| a.iter().find(|x| x.name == n).and_then(|x| x.value.clone()))
            };
            let src = img
                .and_then(|i| literal(&i.src))
                .or_else(|| attr_of("src"))
                .filter(|s| !s.is_empty());
            let icon_name = match k {
                Node::Element { tag, attrs, .. } if tag == "svg" => attrs
                    .iter()
                    .find(|a| a.name == "data-icon")
                    .and_then(|a| a.value.clone()),
                _ => None,
            };
            let written = revel_edit::make::text_of(k).trim().to_string();
            let is_img = img.is_some() || raw_img.is_some();
            let text = !is_img && icon_name.is_none() && tag != "a" && !written.is_empty();
            let name = revel_model::layer_name(k)
                .map(str::to_string)
                .or_else(|| (tag == "a").then(|| first_text(k)).flatten())
                .or_else(|| text.then(|| written.clone()))
                .or_else(|| {
                    icon_name
                        .as_deref()
                        .map(|n| crate::names::humanize(n.rsplit(['/', ':']).next().unwrap_or(n)))
                })
                .or_else(|| {
                    img.and_then(|i| i.alt.as_deref().and_then(literal))
                        .or_else(|| attr_of("alt"))
                        .filter(|a| !a.trim().is_empty())
                })
                .or_else(|| {
                    src.as_deref().map(|s| {
                        let s = s.split(['?', '#']).next().unwrap_or(s);
                        let f = s.rsplit('/').next().unwrap_or(s);
                        crate::names::humanize(f.rsplit_once('.').map_or(f, |(a, _)| a))
                    })
                })
                .unwrap_or_default();
            Some(Item {
                id,
                tag,
                src,
                img: is_img,
                name,
                href: first_href(k).unwrap_or_default(),
                text: text && revel_model::layer_name(k).is_none(),
                icon: icon_name.is_some(),
            })
        })
        .collect()
}

#[component]
pub fn ItemsList(
    at: Target,
    /// Liens d'un menu : « Ajouter un lien » copie le dernier lien (sinon : image ajoutée).
    #[prop(optional)]
    links: bool,
    /// Nombre d'éléments fixe (image révélée : dessous et dessus) : ni ajout, ni retrait.
    #[prop(optional)]
    fixed: bool,
    /// Défilement (D-217) : éléments texte, image ou icône ; un texte se modifie sur place.
    #[prop(optional)]
    ticker: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let at = StoredValue::new(at);
    let items = Memo::new(move |_| {
        let at = at.get_value();
        ed.doc.with(|d| {
            d.as_ref()
                .and_then(|d| revel_edit::address::node(d, &at).ok())
                .map(items_of)
                .unwrap_or_default()
        })
    });
    // Élément sans nom : « Élément n » d'après sa position.
    let named = Memo::new(move |_| {
        items
            .get()
            .into_iter()
            .enumerate()
            .map(|(i, mut it)| {
                if fixed {
                    // Image révélée : dessous, puis dessus.
                    it.name = ui.now(
                        if i == 0 {
                            "reveal-under"
                        } else {
                            "reveal-over"
                        },
                        &[],
                    );
                } else if it.name.is_empty() {
                    it.name = ui.now("items-item", &[("n", (i + 1).to_string())]);
                }
                it
            })
            .collect::<Vec<_>>()
    });
    let base = move || ed.base.get().unwrap_or_default();
    let target = move |id: &str| Target {
        owner: at.get_value().owner,
        node: id.to_string(),
    };
    let select = move |it: &Item| {
        ed.selected.set(Some(Selection {
            id: it.id.clone(),
            tag: it.tag.clone(),
            label: it.name.clone(),
        }));
        ed.select_and_reveal(&it.id);
    };
    // Ligne `i` placée au rang `j` (poignée de glisser, D-200).
    let step = move |i: usize, j: usize| {
        let list = items.get_untracked();
        if i >= list.len() || j >= list.len() || i == j {
            return;
        }
        let id = list[i].id.clone();
        // Position dans la liste des enfants (textes et conditions compris).
        let index = ed.doc.with_untracked(|d| {
            let d = d.as_ref()?;
            let (_, k) = revel_edit::address::locate(d, &target(&list[j].id)).ok()?;
            Some(k)
        });
        if let Some(index) = index {
            ed.apply(
                ui,
                Command::Move {
                    at: target(&id),
                    to: Parent::of(&at.get_value(), Branch::Children),
                    index,
                },
                false,
            );
        }
    };
    let replace = move |id: String| {
        crate::library::pick_image(ui, crate::library::media_shelf(ed), move |url| {
            let cmd = ed.doc.with_untracked(|d| {
                let d = d.as_ref()?;
                let n = revel_edit::address::node(d, &target(&id)).ok()?;
                let img = revel_edit::make::first_image(n)?;
                let mut i = img.clone();
                i.src = quote(&url);
                if let Some(a) = d.library.alt.get(&url) {
                    i.alt = Some(quote(a));
                }
                Some(Command::SetImage {
                    at: target(img.id.as_deref()?),
                    image: i,
                })
            });
            if let Some(c) = cmd {
                ed.apply(ui, c, false);
            }
        });
    };
    // Lien ajouté vers `href`, nommé `text` (audit M6 : plus une copie du dernier lien).
    let push_link = move |text: String, href: String| {
        let cmd = ed.doc.with_untracked(|d| {
            revel_edit::make::add_link_item(d.as_ref()?, &at.get_value(), &text, &href).ok()
        });
        if let Some((c, _)) = cmd {
            ed.apply_keep(ui, c);
        }
    };
    // « Ajouter un lien » : une page du site, une adresse web ou une nouvelle page.
    let add_link = move |e: leptos::ev::MouseEvent| {
        use crate::ctxmenu::{CtxItem, open};
        let mut list: Vec<CtxItem> = ed
            .pages
            .with_untracked(|ps| {
                ps.iter()
                    .filter(|p| p.page.is_some() && p.collection.is_none())
                    .map(|p| {
                        let title = if p.title.trim().is_empty() {
                            p.url.clone()
                        } else {
                            p.title.clone()
                        };
                        (title, p.url.clone())
                    })
                    .collect::<Vec<_>>()
            })
            .into_iter()
            .map(|(title, url)| {
                let (t, u) = (title.clone(), url.clone());
                CtxItem::new(title, move || push_link(t.clone(), u.clone()))
                    .icon(icons::page)
                    .note(url)
            })
            .collect();
        list.push(
            CtxItem::new(ui.now("items-link-web", &[]), move || {
                ui.ask.set(Some(crate::dialog::Ask::input(
                    ui.now("items-add-link", &[]),
                    ui.now("items-link-address", &[]),
                    "https://".into(),
                    ui.now("action-add", &[]),
                    move |url| {
                        let url = url.trim().to_string();
                        if url.is_empty() || url == "https://" {
                            return;
                        }
                        let name = url
                            .trim_start_matches("https://")
                            .trim_start_matches("http://")
                            .trim_start_matches("www.")
                            .split(['/', '?'])
                            .next()
                            .unwrap_or_default()
                            .to_string();
                        push_link(name, url);
                    },
                )));
            })
            .icon(icons::link)
            .sep(),
        );
        list.push(
            CtxItem::new(ui.now("items-link-new-page", &[]), move || {
                ui.ask.set(Some(crate::dialog::Ask::input(
                    ui.now("pages-new", &[]),
                    ui.now("items-link-page-name", &[]),
                    String::new(),
                    ui.now("action-add", &[]),
                    move |name| {
                        let name = name.trim().to_string();
                        let href = ed.doc.with_untracked(|d| {
                            d.as_ref()
                                .map(|d| revel_edit::make::new_page(d, &name, "").path)
                        });
                        if let (false, Some(href)) = (name.is_empty(), href) {
                            push_link(name.clone(), href);
                            crate::pageops::create(ui, ed, &name, "");
                        }
                    },
                )));
            })
            .icon(icons::plus),
        );
        open(ui, &e, list);
    };
    let rename = move |id: String, text: String| {
        // Élément texte d'un défilement : son texte (D-217).
        let is_text = items.with_untracked(|l| l.iter().any(|x| x.id == id && x.text));
        if !links && !is_text {
            // Image d'un diaporama : nom du calque.
            crate::layers::rename_layer(ui, ed, target(&id), &text);
            return;
        }
        let cmd = ed.doc.with_untracked(|d| {
            revel_edit::make::rename_link_item(d.as_ref()?, &target(&id), &text).ok()
        });
        if let Some(c) = cmd {
            ed.apply_keep(ui, c);
        }
    };
    // Adresse d'un lien changée sur place.
    let set_href = move |id: String, href: String| {
        let link = ed.doc.with_untracked(|d| {
            let n = revel_edit::address::node(d.as_ref()?, &target(&id)).ok()?;
            first_link_id(n)
        });
        if let Some(l) = link {
            ed.apply_keep(
                ui,
                Command::SetAttr {
                    at: target(&l),
                    name: "href".into(),
                    value: Some(href),
                },
            );
        }
    };
    let add = move |_| {
        crate::library::pick_image(ui, crate::library::media_shelf(ed), move |url| {
            let cmd = ed.doc.with_untracked(|d| {
                let d = d.as_ref()?;
                let alt = d.library.alt.get(&url).cloned().unwrap_or_default();
                revel_edit::make::add_image_item(d, &at.get_value(), &url, &alt).ok()
            });
            if let Some((c, _)) = cmd {
                ed.apply_keep(ui, c);
            }
        });
    };
    // Dimensions des images, lues à leur chargement (détail de chaque ligne).
    let dims = RwSignal::new(std::collections::HashMap::<String, (u32, u32)>::new());
    Effect::new(move |_| {
        let b = base();
        for it in items.get() {
            let Some(src) = it.src else { continue };
            if dims.with_untracked(|d| d.contains_key(&src)) {
                continue;
            }
            let Ok(img) = web_sys::HtmlImageElement::new() else {
                continue;
            };
            let (i2, s2) = (img.clone(), src.clone());
            let done = wasm_bindgen::closure::Closure::once_into_js(move || {
                let (w, h) = (i2.natural_width(), i2.natural_height());
                if w > 0 {
                    let _ = dims.try_update(|d| d.insert(s2, (w, h)));
                }
            });
            img.set_onload(Some(wasm_bindgen::JsCast::unchecked_ref(&done)));
            img.set_src(&crate::library::thumb_src(&b, &src));
        }
    });
    let rows = Signal::derive(move || {
        let b = base();
        named
            .get()
            .into_iter()
            .map(|it| {
                let icon: fn() -> AnyView = if links {
                    icons::link
                } else if it.img {
                    icons::image
                } else if it.text {
                    icons::text
                } else if it.icon {
                    icons::sparkle
                } else {
                    icons::box_
                };
                let meta = if links {
                    it.href.clone()
                } else {
                    it.src
                        .as_ref()
                        .and_then(|s| dims.with(|d| d.get(s).copied()))
                        .map(|(w, h)| format!("{w} × {h}"))
                        .unwrap_or_default()
                };
                let row = crate::itemlist::Row::new(it.id.clone(), it.name.clone(), icon)
                    .meta(meta)
                    .thumb(it.src.as_ref().map(|s| crate::library::thumb_src(&b, s)));
                if links { row.mono() } else { row }
            })
            .collect::<Vec<_>>()
    });
    let active = Signal::derive(move || ed.selected.with(|s| s.as_ref().map(|s| s.id.clone())));
    let id_at = move |i: usize| items.with_untracked(|l| l.get(i).map(|x| x.id.clone()));
    let pick = Callback::new(move |i: usize| {
        if let Some(it) = named.with_untracked(|l| l.get(i).cloned()) {
            select(&it);
        }
    });
    let crop = Callback::new(move |i: usize| {
        let Some(id) = id_at(i) else { return };
        let img = ed.doc.with_untracked(|d| {
            let d = d.as_ref()?;
            let n = revel_edit::address::node(d, &target(&id)).ok()?;
            crate::crop::img_in(n)
        });
        if let Some(img) = img {
            ed.crop.set(Some(target(&img)));
        }
    });
    let menu = Callback::new(move |i: usize| {
        let Some(id) = id_at(i) else {
            return Vec::new();
        };
        let has_img = items.with_untracked(|l| l.get(i).is_some_and(|x| x.img));
        if !has_img {
            return Vec::new();
        }
        let id2 = id.clone();
        vec![
            crate::ctxmenu::CtxItem::new(ui.now("items-replace", &[]), move || replace(id.clone()))
                .icon(icons::image),
            crate::ctxmenu::CtxItem::new(ui.now("crop-title", &[]), move || {
                let img = ed.doc.with_untracked(|d| {
                    let d = d.as_ref()?;
                    crate::crop::img_in(revel_edit::address::node(d, &target(&id2)).ok()?)
                });
                if let Some(img) = img {
                    ed.crop.set(Some(target(&img)));
                }
            })
            .icon(icons::crop),
        ]
    });
    let rename_cb = Callback::new(move |(i, v): (usize, String)| {
        if let Some(id) = id_at(i) {
            rename(id, v)
        }
    });
    let dup = Callback::new(move |i: usize| {
        if let Some(id) = id_at(i) {
            ed.apply_keep(ui, Command::Duplicate { at: target(&id) })
        }
    });
    let remove = Callback::new(move |i: usize| {
        if let Some(id) = id_at(i) {
            ed.apply(ui, Command::Remove { at: target(&id) }, false)
        }
    });
    let moved = Callback::new(move |(i, j): (usize, usize)| step(i, j));
    // Élément ajouté : son nom (texte) saisi aussitôt.
    let renaming = RwSignal::new(None::<String>);
    if ticker {
        let push = move |text: Option<String>, icon: Option<&'static str>| {
            let cmd = ed.doc.with_untracked(|d| {
                revel_edit::make::add_ticker_item(
                    d.as_ref()?,
                    &at.get_value(),
                    text.as_deref(),
                    icon,
                )
                .ok()
            });
            if let Some((c, id)) = cmd {
                ed.apply_keep(ui, c);
                if text.is_some() {
                    renaming.set(Some(id));
                }
            }
        };
        return view! {
            <crate::itemlist::ItemList list="items" title="items-title" rows=rows active=active
                on_pick=pick on_select=pick on_thumb=crop menu=menu on_rename=rename_cb
                on_duplicate=dup on_remove=remove on_move=moved renaming=renaming/>
            <div class="items-adds">
                <button class="btn btn--small" data-action="ticker-add-text" title=ui.t("ticker-add-text-help")
                    on:click=move |_| push(Some(ui.now("ticker-new-item", &[])), None)>{icons::plus()}<span>{ui.t("ticker-add-text")}</span></button>
                <button class="btn btn--small" data-action="ticker-add-image" on:click=add>{icons::plus()}<span>{ui.t("ticker-add-image")}</span></button>
                <button class="btn btn--small" data-action="ticker-add-icon" title=ui.t("ticker-add-icon-help")
                    on:click=move |_| push(None, Some("etoile"))>{icons::plus()}<span>{ui.t("ticker-add-icon")}</span></button>
            </div>
        }
        .into_any();
    }
    if fixed {
        // Image révélée : dessous et dessus, ni ajout, ni retrait, ni ordre.
        view! {
            <crate::itemlist::ItemList list="items" title="items-title" rows=rows active=active
                on_pick=pick on_select=pick on_thumb=crop menu=menu/>
        }
        .into_any()
    } else if links {
        view! {
            <crate::itemlist::ItemList list="items-links" title="items-links" rows=rows active=active
                on_pick=pick on_select=pick on_rename=rename_cb
                on_meta=Callback::new(move |(i, v): (usize, String)| if let Some(id) = id_at(i) { set_href(id, v) })
                meta_key="items-link-address"
                on_duplicate=dup on_remove=remove on_move=moved
                add_key="items-add-link" on_add=Callback::new(add_link)/>
        }
        .into_any()
    } else {
        view! {
            <crate::itemlist::ItemList list="items" title="items-title" rows=rows active=active
                on_pick=pick on_select=pick on_thumb=crop menu=menu on_rename=rename_cb
                on_duplicate=dup on_remove=remove on_move=moved
                add_key="items-add-image" on_add=Callback::new(add)/>
        }
        .into_any()
    }
}

/// Premier texte écrit d'un nœud (nom d'un onglet).
fn first_text(n: &Node) -> Option<String> {
    if let Node::Text { text } = n {
        let t = text.trim();
        return (!t.is_empty()).then(|| t.to_string());
    }
    revel_model::ids::child_lists(n)
        .into_iter()
        .flat_map(|l| l.iter())
        .find_map(first_text)
}
