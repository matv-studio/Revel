//! Section « Au clic » d'une image ou d'une vidéo (Styles, D-222) : rien, agrandir (visionneuse :
//! ouverture, fond, galerie de la section, légende, rang), ouvrir le fichier, ou lien (l'élément
//! est mis dans un lien, choisi ensuite). Écrit l'interaction `click zoom:… self` ou
//! `click open self` du média ([`revel_edit::actions`]) : la même se règle dans Interactions.

use crate::editor::Ed;
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::Command;
use revel_edit::actions::{self, MediaClick, ZOOM_OPENINGS, Zoom};
use revel_model::Node;

/// Balises des médias qui ont la section.
pub fn is_media(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "img" | "picture" | "video"
    )
}

/// Choix d'un groupe de boutons : libellé, info-bulle, choisi, changement appliqué.
type SegOpt = (
    &'static str,
    &'static str,
    bool,
    Box<dyn Fn(&mut Zoom) + Send + Sync>,
);

/// Réglages d'un média agrandi, partagés par la section et la carte d'Interactions.
pub fn zoom_rows(
    ui: Ui,
    ed: Ed,
    z: Zoom,
    change: impl Fn(Box<dyn Fn(&mut Zoom)>) + Copy + Send + Sync + 'static,
) -> AnyView {
    use revel_style::values::Rgba;
    let sx = crate::styles::Sx::new(ui, ed);
    let back = z
        .backdrop
        .as_ref()
        .map(|(c, n)| format!("#{c}{:02x}", ((*n as f64) * 255.0 / 100.0).round() as u8));
    let back2 = back.clone();
    let open = z.open.clone();
    let gallery = z.gallery;
    let seg = move |opts: Vec<SegOpt>| {
        let opts: Vec<_> = opts
            .into_iter()
            .map(|(k, help, on, f)| (k, help, on, std::sync::Arc::new(f)))
            .collect();
        view! {
            <div class="seg seg--small" role="radiogroup">
                {opts.into_iter().map(|(k, help, on, f)| view! {
                    <button type="button" role="radio" class:is-on=on aria-checked=on.to_string()
                        title=ui.t(help) aria-label=ui.t(k)
                        on:click=move |_| { let f = f.clone(); change(Box::new(move |x| f(x))) }>
                        <span>{ui.t(k)}</span>
                    </button>
                }).collect_view()}
            </div>
        }
    };
    let switch = move |key: &'static str, help: &'static str, on: bool, f: fn(&mut Zoom, bool)| {
        view! {
            <div class="style-row" data-zoom=key>
                <span class="style-label" title=ui.t(help)><span class="style-label-text">{ui.t(key)}</span></span>
                <div class="style-control">
                    <label class="switch">
                        <input type="checkbox" prop:checked=on aria-label=ui.t(key)
                            on:change=move |e| { let v = event_target_checked(&e); change(Box::new(move |x| f(x, v))) }/>
                        <span class="switch-track"></span>
                    </label>
                </div>
            </div>
        }
    };
    let openings = ZOOM_OPENINGS
        .iter()
        .map(|o| {
            let o2 = o.to_string();
            let f: Box<dyn Fn(&mut Zoom) + Send + Sync> =
                Box::new(move |x: &mut Zoom| x.open = o2.clone());
            let (k, help) = match *o {
                "zoom" => ("click-open-zoom", "click-open-zoom-help"),
                "fade" => ("click-open-fade", "click-open-fade-help"),
                _ => ("click-open-none", "click-open-none-help"),
            };
            (k, help, *o == open, f)
        })
        .collect::<Vec<SegOpt>>();
    view! {
        <div class="style-row" data-zoom="opening">
            <span class="style-label" title=ui.t("click-opening-help")><span class="style-label-text">{ui.t("click-opening")}</span></span>
            <div class="style-control">{seg(openings)}</div>
        </div>
        <div class="style-row" data-zoom="backdrop">
            <span class="style-label" title=ui.t("click-backdrop-help")><span class="style-label-text">{ui.t("ov-backdrop")}</span></span>
            <div class="style-control">
                <crate::styles::ColorInput sx
                    value=Signal::derive(move || back.clone())
                    hint=Signal::derive(|| "transparent".to_string())
                    resolved=Signal::derive(move || back2.clone().unwrap_or_else(|| "transparent".into()))
                    on_preview=Callback::new(|_: String| {})
                    on_commit=Callback::new(move |v: Option<String>| {
                        let b = v.as_deref().and_then(Rgba::parse).filter(|c| c.a > 0.0)
                            .map(|c| (c.hex6().trim_start_matches('#').to_string(), (c.a * 100.0).round() as u32));
                        change(Box::new(move |x| x.backdrop = b.clone()))
                    })
                    label="ov-backdrop"/>
            </div>
        </div>
        <div class="style-row" data-zoom="browse">
            <span class="style-label" title=ui.t("click-browse-help")><span class="style-label-text">{ui.t("click-browse")}</span></span>
            <div class="style-control">{seg(vec![
                ("click-browse-one", "click-browse-one-help", !gallery, Box::new(|x: &mut Zoom| x.gallery = false)),
                ("click-browse-gallery", "click-browse-gallery-help", gallery, Box::new(|x: &mut Zoom| x.gallery = true)),
            ])}</div>
        </div>
        {switch("click-caption", "click-caption-help", z.caption, |x, v| x.caption = v)}
        {gallery.then(|| switch("click-count", "click-count-help", z.count, |x, v| x.count = v))}
    }
    .into_any()
}

/// Interactions écrites d'un nœud qui porte des attributs (élément, utilisation, image optimisée,
/// [`Node::attrs`]) : `Some(valeur)` (absentes : `Some(None)`) ; `None` pour un autre nœud.
pub fn on_of(node: &Node) -> Option<Option<String>> {
    node.attrs().map(|attrs| {
        attrs
            .iter()
            .find(|a| a.name == "data-revel-on")
            .and_then(|a| a.value.clone())
    })
}

/// Commande qui écrit les interactions `value` sur `node` (`None` ou vide : retirées) ; `None`
/// si elles sont déjà ainsi ou si le nœud n'a pas d'attributs.
pub fn set_on(at: revel_edit::Target, node: &Node, value: Option<String>) -> Option<Command> {
    let value = value.filter(|v| !v.trim().is_empty());
    let now = on_of(node)?;
    match value {
        None if now.is_none() => None,
        None => Some(Command::RemoveAttr {
            at,
            name: "data-revel-on".into(),
        }),
        Some(v) => Some(Command::SetAttr {
            at,
            name: "data-revel-on".into(),
            value: Some(v),
        }),
    }
}

/// Interactions d'un média (image ou vidéo, écrite ou optimisée), voir [`on_of`].
fn media_on(node: &Node) -> Option<Option<String>> {
    match node {
        Node::Element { tag, .. } if is_media(tag) => on_of(node),
        Node::Image(_) => on_of(node),
        _ => None,
    }
}

/// Commande qui écrit les interactions `list` sur le média `node` (vide : retirées).
fn write_on(at: revel_edit::Target, node: &Node, list: &[actions::Rule]) -> Option<Command> {
    set_on(at, node, Some(actions::write(list)))
}

/// Section « Au clic » de l'onglet Styles, pour une image ou une vidéo.
#[component]
pub fn ClickSection() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ed = expect_context::<Ed>();
    let media = Memo::new(move |_| {
        ed.selected
            .with(|s| s.as_ref().is_some_and(|s| is_media(&s.tag)))
    });
    // Interactions du média et lien qui le contient.
    let state = Memo::new(move |_| {
        if !media.get() {
            return None;
        }
        let at = ed.selected_target()?;
        ed.doc.with(|d| {
            let d = d.as_ref()?;
            let node = revel_edit::address::node(d, &at).ok()?;
            let value = media_on(node)?;
            let in_link = revel_edit::address::locate(d, &at)
                .ok()
                .and_then(|(p, _)| {
                    let parent = revel_edit::Target {
                        owner: p.owner,
                        node: p.node?,
                    };
                    match revel_edit::address::node(d, &parent).ok()? {
                        Node::Element { tag, .. } => Some(tag.eq_ignore_ascii_case("a")),
                        _ => None,
                    }
                })
                .unwrap_or(false);
            let rules = value
                .as_deref()
                .map(actions::parse)
                .unwrap_or(Some(Vec::new()));
            Some((at, rules, in_link))
        })
    });
    // Écrit sur le média choisi et sur les autres images et vidéos choisies avec lui (galerie
    // faite à la main : toutes ses images en une fois), chacune gardant ses autres interactions.
    let write = move |c: MediaClick| {
        let Some((at, Some(_), _)) = state.get_untracked() else {
            return;
        };
        let mut targets = vec![at.clone()];
        targets.extend(ed.targets().into_iter().filter(|t| *t != at));
        let cmds: Vec<Command> = ed.doc.with_untracked(|d| {
            let Some(d) = d.as_ref() else {
                return Vec::new();
            };
            targets
                .into_iter()
                .filter_map(|t| {
                    let node = revel_edit::address::node(d, &t).ok()?;
                    let value = media_on(node)?;
                    let rules = match value.as_deref() {
                        Some(v) => actions::parse(v)?,
                        None => Vec::new(),
                    };
                    let list = actions::set_media_click(&rules, &c);
                    if list == rules {
                        return None;
                    }
                    write_on(t, node, &list)
                })
                .collect()
        });
        match cmds.len() {
            0 => {}
            1 => ed.apply(ui, cmds.into_iter().next().expect("une commande"), false),
            _ => ed.apply(ui, Command::Batch { commands: cmds }, false),
        }
    };
    let choose = move |v: String| match v.as_str() {
        "zoom" => write(MediaClick::Zoom(Zoom::default())),
        "open" => write(MediaClick::Open),
        "link" => {
            // Média mis dans un lien (agrandissement retiré), puis le lien choisi : son adresse se
            // règle dans sa section Lien.
            let Some((at, Some(rules), _)) = state.get_untracked() else {
                return;
            };
            let list = actions::set_media_click(&rules, &MediaClick::Nothing);
            let mut cmds = Vec::new();
            if list.len() != rules.len()
                && let Some(c) = ed.doc.with_untracked(|d| {
                    let node = revel_edit::address::node(d.as_ref()?, &at).ok()?;
                    write_on(at.clone(), node, &list)
                })
            {
                cmds.push(c);
            }
            cmds.push(Command::Wrap {
                at,
                tag: "a".into(),
            });
            ed.apply(ui, Command::Batch { commands: cmds }, false);
            ed.post(serde_json::json!({ "type": "nav", "dir": "parent" }));
        }
        _ => write(MediaClick::Nothing),
    };
    move || {
        let (_, rules, in_link) = state.get()?;
        // Interactions écrites à la main (illisibles) : réglées dans Interactions.
        let rules = rules?;
        let click = actions::media_click(&rules);
        let cur = match (&click, in_link) {
            (_, true) => "link",
            (MediaClick::Zoom(_), _) => "zoom",
            (MediaClick::Open, _) => "open",
            (MediaClick::Nothing, _) => "none",
        };
        let set = cur != "none";
        let options = [
            ("none", "click-none", "click-none-help"),
            ("zoom", "click-zoom", "click-zoom-help"),
            ("open", "click-file", "click-file-help"),
            ("link", "click-link", "click-link-help"),
        ];
        Some(view! {
            <details class="style-section click-section" open=true>
                <summary>
                    <span>{ui.t("click-title")}</span>
                    <i class="dot" class:is-on=set aria-hidden="true"></i>
                </summary>
                <div class="style-section-body">
                    <div class="style-row" data-zoom="action">
                        <span class="style-label" title=ui.t("click-title-help")><span class="style-label-text">{ui.t("click-action")}</span></span>
                        <div class="style-control">
                            <div class="select">
                                <select class="input click-action" aria-label=ui.t("click-action")
                                    prop:disabled=in_link
                                    on:change=move |e| choose(event_target_value(&e))>
                                    {options.into_iter().map(|(v, k, help)| view! {
                                        <option value=v selected=v == cur title=ui.tx(help, &[])>{ui.t(k)}</option>
                                    }).collect_view()}
                                </select>
                            </div>
                        </div>
                    </div>
                    {in_link.then(|| view! {
                        <button type="button" class="btn btn--small parent-edit click-edit-link"
                            on:click=move |_| ed.post(serde_json::json!({ "type": "nav", "dir": "parent" }))>
                            {icons::link()}{ui.t("click-link-edit")}
                        </button>
                    })}
                    {match click {
                        MediaClick::Zoom(z) if !in_link => Some(zoom_rows(ui, ed, z, move |f| {
                            if let Some((_, Some(rules), _)) = state.get_untracked()
                                && let MediaClick::Zoom(mut z) = actions::media_click(&rules)
                            {
                                f(&mut z);
                                write(MediaClick::Zoom(z));
                            }
                        })),
                        _ => None,
                    }}
                </div>
            </details>
        })
    }
}
