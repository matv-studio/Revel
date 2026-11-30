//! Champs d'un formulaire dans le panneau Styles (audit M7, D-199, maquette validée le
//! 24/11/2026) : liste des champs (nom, sorte, obligatoire, monter, descendre, retirer), « Ajouter
//! un champ » par sorte, valeurs d'une liste déroulante. Double-clic sur un nom : renommer.

use crate::editor::Ed;
use crate::{Ui, icons};
use leptos::prelude::*;
use revel_edit::formfields::{self, FieldKind};
use revel_edit::{Command, Target};

fn kind_label(ui: Ui, k: FieldKind) -> String {
    ui.now(&format!("form-field-{}", k.key()), &[])
}

fn kind_icon_fn(k: FieldKind) -> fn() -> AnyView {
    match k {
        FieldKind::Dropdown | FieldKind::Radio => icons::list_ordered,
        FieldKind::Checkbox => icons::check,
        FieldKind::Date => icons::clock,
        FieldKind::File => icons::upload,
        FieldKind::LongText | FieldKind::Email | FieldKind::Phone | FieldKind::Text => icons::text,
    }
}

thread_local! {
    /// Champ ajouté dont le nom est à saisir une fois le panneau redessiné.
    static PENDING_RENAME: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Liste des champs du formulaire `at`.
pub fn fields(ui: Ui, ed: Ed, at: &Target) -> AnyView {
    let at = StoredValue::new(at.clone());
    let list = Memo::new(move |_| {
        ed.doc.with(|d| {
            d.as_ref()
                .and_then(|d| revel_edit::address::node(d, &at.get_value()).ok())
                .map(formfields::fields)
                .unwrap_or_default()
        })
    });
    let target = move |id: &str| Target {
        owner: at.get_value().owner,
        node: id.to_string(),
    };
    // Le panneau est redessiné après chaque modification : le champ tout juste ajouté, à nommer,
    // est gardé le temps de ce redessin.
    let renaming = RwSignal::new(PENDING_RENAME.with(|p| p.borrow_mut().take()));
    // Champ déplié (valeurs d'une liste déroulante).
    let open = RwSignal::new(None::<String>);
    let rename = move |id: String, text: String| {
        renaming.set(None);
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let cmd = ed.doc.with_untracked(|d| {
            revel_edit::make::rename_link_item(d.as_ref()?, &target(&id), &text).ok()
        });
        if let Some(c) = cmd {
            ed.apply_keep(ui, c);
        }
    };
    // Champ `i` placé au rang `j` (poignée de glisser, D-200).
    let step = move |i: usize, j: usize| {
        let l = list.get_untracked();
        if i >= l.len() || j >= l.len() || i == j {
            return;
        }
        let id = l[i].id.clone();
        let place = ed
            .doc
            .with_untracked(|d| revel_edit::address::locate(d.as_ref()?, &target(&l[j].id)).ok());
        if let Some((to, index)) = place {
            ed.apply_keep(
                ui,
                Command::Move {
                    at: target(&id),
                    to,
                    index,
                },
            );
        }
    };
    let add = move |e: leptos::ev::MouseEvent| {
        use crate::ctxmenu::{CtxItem, open as show};
        let items = FieldKind::ALL
            .into_iter()
            .map(|k| {
                CtxItem::new(kind_label(ui, k), move || {
                    let options: Vec<String> = (1..=2)
                        .map(|n| ui.now("form-option", &[("n", n.to_string())]))
                        .collect();
                    let label = kind_label(ui, k);
                    let cmd = ed.doc.with_untracked(|d| {
                        formfields::add_field(d.as_ref()?, &at.get_value(), k, &label, &options)
                            .ok()
                    });
                    if let Some((c, id)) = cmd {
                        // Nom à donner tout de suite.
                        PENDING_RENAME.with(|p| *p.borrow_mut() = Some(id.clone()));
                        renaming.set(Some(id));
                        ed.apply_keep(ui, c);
                    }
                })
                .icon(kind_icon_fn(k))
            })
            .collect();
        show(ui, &e, items);
    };
    let rows = Signal::derive(move || {
        list.get()
            .into_iter()
            .map(|f| {
                crate::itemlist::Row::new(f.id.clone(), f.label.clone(), kind_icon_fn(f.kind))
                    .meta(kind_label(ui, f.kind))
                    .mark(f.required.then_some(" *"))
                    .kind(f.kind.key())
            })
            .collect::<Vec<_>>()
    });
    let at_i = move |i: usize| list.with_untracked(|l| l.get(i).cloned());
    view! {
        <div class="insp-group form-fields" data-tool="form-fields">
            <crate::itemlist::ItemList list="form-fields" title="form-fields" rows=rows renaming=renaming
                active=Signal::derive(move || open.get())
                on_pick=Callback::new(move |i: usize| if let Some(f) = at_i(i) {
                    // Le formulaire reste sélectionné ; une liste déroulante montre ses valeurs.
                    open.update(|o| *o = if o.as_deref() == Some(f.id.as_str()) { None } else { Some(f.id.clone()) });
                })
                on_rename=Callback::new(move |(i, v): (usize, String)| if let Some(f) = at_i(i) { rename(f.id, v) })
                on_duplicate=Callback::new(move |i: usize| if let Some(f) = at_i(i) { ed.apply_keep(ui, Command::Duplicate { at: target(&f.id) }) })
                on_remove=Callback::new(move |i: usize| if let Some(f) = at_i(i) { ed.apply(ui, Command::Remove { at: target(&f.id) }, false) })
                on_move=Callback::new(move |(i, j): (usize, usize)| step(i, j))
                menu=Callback::new(move |i: usize| {
                    let Some(f) = at_i(i) else { return Vec::new() };
                    let c = f.control.clone();
                    vec![crate::ctxmenu::CtxItem::new(ui.now("form-field-required", &[]), move || {
                        ed.apply_keep(ui, formfields::set_required(&target(&c), !f.required))
                    }).icon(if f.required { icons::check } else { icons::blank })]
                })
                actions=Callback::new(move |i: usize| {
                    let Some(f) = at_i(i) else { return ().into_any() };
                    let (c, req) = (f.control.clone(), f.required);
                    view! {
                        <button class="icon-btn icon-btn--small form-required" class:is-on=req data-action="form-required"
                            title=ui.t("form-field-required") aria-label=ui.t("form-field-required") aria-pressed=req.to_string()
                            on:click=move |_| ed.apply_keep(ui, formfields::set_required(&target(&c), !req))>"*"</button>
                    }.into_any()
                })
                after=Callback::new(move |i: usize| {
                    let Some(f) = at_i(i) else { return ().into_any() };
                    if f.kind != FieldKind::Dropdown {
                        return ().into_any();
                    }
                    let (id, control) = (f.id.clone(), f.control.clone());
                    let options = Signal::stored(f.options.clone());
                    view! {
                        <Show when=move || open.get().as_deref() == Some(id.as_str())>
                            <div class="form-options" data-options=control.clone()>
                                <span class="label">{ui.t("form-field-options")}</span>
                                <crate::cmsfields::RowsEditor items=options set=Callback::new({ let control = control.clone(); move |v: Vec<String>| {
                                    let v: Vec<String> = v.iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
                                    let cmd = ed.doc.with_untracked(|d| formfields::set_options(d.as_ref()?, &target(&control), &v).ok());
                                    if let Some(c) = cmd {
                                        ed.apply_keep(ui, c);
                                    }
                                } })/>
                            </div>
                        </Show>
                    }.into_any()
                })
                add_key="form-field-add" on_add=Callback::new(add)/>
        </div>
    }
    .into_any()
}
