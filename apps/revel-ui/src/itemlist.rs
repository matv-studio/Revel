//! Liste d'éléments unique (audit 1.0 § 6, D-211, maquette validée le 30/11/2026) : onglets,
//! volets d'un accordéon, boutons d'un filtre, liens d'une barre de navigation ou d'un menu,
//! éléments d'un diaporama ou d'un défilement, champs d'un formulaire. Une ligne de 32 px :
//! poignée, vignette ou icône, nom (double-clic : renommer sur place), détail grisé à droite
//! (double-clic : le modifier quand il se règle ici) ; au survol, Dupliquer et Retirer à la
//! place du détail ; clic droit : Renommer, actions propres à la liste, Dupliquer, Choisir dans
//! la page, Retirer. Clavier sur une ligne : F2 renomme, Suppr retire.

use crate::ctxmenu::CtxItem;
use crate::{Ui, icons};
use leptos::prelude::*;

/// Une ligne de la liste.
#[derive(Clone)]
pub struct Row {
    /// Identifiant stable (élément du document, champ…).
    pub key: String,
    pub name: String,
    /// Détail à droite (dimensions, adresse, sorte de champ) ; vide : rien.
    pub meta: String,
    /// Détail en chasse fixe (adresse).
    pub mono: bool,
    /// Vignette (adresse prête à afficher) ; sinon l'icône.
    pub thumb: Option<String>,
    pub icon: fn() -> AnyView,
    /// Marque après le nom (champ obligatoire).
    pub mark: Option<&'static str>,
    /// Sorte de l'élément (`data-kind` : sorte de champ d'un formulaire).
    pub kind: Option<&'static str>,
}

impl Row {
    pub fn new(key: impl Into<String>, name: impl Into<String>, icon: fn() -> AnyView) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            meta: String::new(),
            mono: false,
            thumb: None,
            icon,
            mark: None,
            kind: None,
        }
    }
    pub fn kind(mut self, k: &'static str) -> Self {
        self.kind = Some(k);
        self
    }
    pub fn meta(mut self, m: impl Into<String>) -> Self {
        self.meta = m.into();
        self
    }
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
    pub fn thumb(mut self, t: Option<String>) -> Self {
        self.thumb = t;
        self
    }
    pub fn mark(mut self, m: Option<&'static str>) -> Self {
        self.mark = m;
        self
    }
    /// Clé de redessin : la ligne est refaite quand ce qu'elle montre change.
    fn sig(&self) -> (String, String, String, Option<String>, Option<&'static str>) {
        (
            self.key.clone(),
            self.name.clone(),
            self.meta.clone(),
            self.thumb.clone(),
            self.mark,
        )
    }
}

/// Champ de saisie sur place (nom ou détail) : Entrée ou sortie du champ garde, Échap annule.
fn inline_input(
    class: &'static str,
    value: String,
    label: String,
    suggest: Option<String>,
    done: Callback<Option<String>>,
) -> AnyView {
    let field = NodeRef::<leptos::html::Input>::new();
    request_animation_frame(move || {
        if let Some(i) = field.try_get_untracked().flatten() {
            let _ = i.focus();
            i.select();
        }
    });
    let closed = StoredValue::new(false);
    // Champ retiré avant sa perte du focus (liste redessinée après Entrée) : rien à faire.
    let finish = move |v: Option<String>| {
        if closed.try_get_value() == Some(false) {
            closed.set_value(true);
            done.try_run(v);
        }
    };
    view! {
        <input class=format!("input {class}") node_ref=field aria-label=label prop:value=value list=suggest
            on:click=|e| e.stop_propagation()
            on:dblclick=|e| e.stop_propagation()
            on:keydown=move |e: leptos::ev::KeyboardEvent| match e.key().as_str() {
                "Enter" => { e.prevent_default(); finish(Some(event_target_value(&e))) }
                "Escape" => { e.stop_propagation(); finish(None) }
                _ => e.stop_propagation(),
            }
            on:blur=move |e| finish(Some(event_target_value(&e)))/>
    }
    .into_any()
}

/// Délai d'un double-clic : au-delà, un clic simple choisit l'élément.
const DOUBLE_CLICK_MS: u64 = 260;

/// Liste d'éléments. `list` : nom stable de la liste (`data-list`, essais) ; `title` : clé du
/// titre ; sans `on_add`, pas de bouton d'ajout. Chaque action absente n'est ni montrée ni
/// proposée dans le clic droit.
#[component]
pub fn ItemList(
    list: &'static str,
    title: &'static str,
    rows: Signal<Vec<Row>>,
    #[prop(optional)] add_key: Option<&'static str>,
    #[prop(optional)] on_add: Option<Callback<leptos::ev::MouseEvent>>,
    /// Clic sur une ligne (choisir l'élément dans la page, déplier…).
    #[prop(optional)]
    on_pick: Option<Callback<usize>>,
    /// Ligne active (élément choisi dans la page).
    #[prop(optional)]
    active: Option<Signal<Option<String>>>,
    #[prop(optional)] on_rename: Option<Callback<(usize, String)>>,
    /// Le détail se modifie sur place (adresse d'un lien) ; clé de son libellé.
    #[prop(optional)]
    on_meta: Option<Callback<(usize, String)>>,
    #[prop(optional)] meta_key: Option<&'static str>,
    /// Propositions du détail (`<datalist>` : pages du site).
    #[prop(optional)]
    meta_list: Option<String>,
    #[prop(optional)] on_duplicate: Option<Callback<usize>>,
    #[prop(optional)] on_remove: Option<Callback<usize>>,
    /// Nombre de lignes en dessous duquel on ne retire plus.
    #[prop(default = 0)]
    min: usize,
    #[prop(optional)] on_move: Option<Callback<(usize, usize)>>,
    /// Entrées propres à la liste dans le clic droit (après Renommer).
    #[prop(optional)]
    menu: Option<Callback<usize, Vec<CtxItem>>>,
    /// « Choisir dans la page » du clic droit.
    #[prop(optional)]
    on_select: Option<Callback<usize>>,
    /// Boutons propres à la liste, au survol (avant Dupliquer).
    #[prop(optional)]
    actions: Option<Callback<usize, AnyView>>,
    /// Contenu affiché sous une ligne (valeurs d'une liste déroulante).
    #[prop(optional)]
    after: Option<Callback<usize, AnyView>>,
    /// Double-clic sur la vignette (recadrage).
    #[prop(optional)]
    on_thumb: Option<Callback<usize>>,
    /// Renommage piloté du dehors (élément tout juste ajouté).
    #[prop(optional)]
    renaming: Option<RwSignal<Option<String>>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let renaming = renaming.unwrap_or_else(|| RwSignal::new(None));
    let meta_list = StoredValue::new(meta_list);
    // Détail en cours de modification.
    let editing_meta = RwSignal::new(None::<String>);
    let index_of = move |key: &str| rows.with_untracked(|r| r.iter().position(|x| x.key == key));
    let can_remove = move || on_remove.is_some() && rows.with(Vec::len) > min;
    let ctx = move |e: leptos::ev::MouseEvent, key: String| {
        let Some(i) = index_of(&key) else {
            return;
        };
        let mut items = Vec::new();
        if on_rename.is_some() {
            let k = key.clone();
            items.push(
                CtxItem::new(ui.now("component-rename", &[]), move || {
                    renaming.set(Some(k.clone()))
                })
                .icon(icons::edit)
                .key("F2".into()),
            );
        }
        if on_meta.is_some() {
            let k = key.clone();
            let label = meta_key.map(|m| ui.now(m, &[])).unwrap_or_default();
            items.push(
                CtxItem::new(label, move || editing_meta.set(Some(k.clone()))).icon(icons::link),
            );
        }
        if let Some(m) = menu {
            items.extend(m.run(i));
        }
        if let Some(d) = on_duplicate {
            items.push(
                CtxItem::new(ui.now("layers-duplicate", &[]), move || d.run(i))
                    .icon(icons::copy)
                    .key("Ctrl+D".into()),
            );
        }
        if let Some(s) = on_select {
            items.push(
                CtxItem::new(ui.now("parts-select", &[]), move || s.run(i)).icon(icons::pointer),
            );
        }
        if let Some(r) = on_remove {
            items.push(
                CtxItem::new(ui.now("action-remove", &[]), move || r.run(i))
                    .icon(icons::trash)
                    .key(ui.now("key-delete", &[]))
                    .danger()
                    .sep()
                    .disabled(rows.with_untracked(Vec::len) <= min),
            );
        }
        crate::ctxmenu::open(ui, &e, items);
    };
    let menu_on = RwSignal::new(None::<String>);
    // Le contour de la ligne visée suit le menu contextuel.
    Effect::new(move |_| {
        if ui.context.with(Option::is_none) {
            menu_on.set(None);
        }
    });
    // Clic simple différé quand la ligne a un double-clic (choix de l'élément annulé par le second).
    let pending = StoredValue::new(None::<leptos::leptos_dom::helpers::TimeoutHandle>);
    let dbl = on_rename.is_some() || on_meta.is_some() || on_thumb.is_some();
    view! {
        <div class="items-list" data-list=list data-sort-list role="list" aria-label=ui.t(title)>
            <div class="items-head">
                <span class="label">{ui.t(title)}</span>
                <span class="items-count">{move || rows.with(Vec::len)}</span>
            </div>
            <For each=move || rows.get() key=Row::sig let:row>
                {
                    let key = StoredValue::new(row.key.clone());
                    let row = StoredValue::new(row);
                    let idx = move || index_of(&key.get_value()).unwrap_or(0);
                    let on = move || active.is_some_and(|a| a.with(|s| s.as_deref() == Some(key.get_value().as_str())));
                    let is_menu = move || menu_on.with(|m| m.as_deref() == Some(key.get_value().as_str()));
                    let renamed = move || renaming.with(|r| r.as_deref() == Some(key.get_value().as_str()));
                    let meta_edit = move || editing_meta.with(|r| r.as_deref() == Some(key.get_value().as_str()));
                    let has_meta = row.with_value(|r| !r.meta.is_empty()) || on_meta.is_some();
                    view! {
                        <div class="items-row" role="listitem" tabindex="0" data-item=key.get_value() data-kind=row.with_value(|r| r.kind) data-sort-row
                            class:is-on=on class:is-menu=is_menu class:has-meta-edit=on_meta.is_some()
                            title=ui.t(if on_rename.is_some() { "items-row-help" } else { "items-row-help-norename" })
                            on:click=move |e: leptos::ev::MouseEvent| {
                                let Some(p) = on_pick else { return };
                                // Double-clic (renommer, adresse, recadrer) : le premier clic ne choisit
                                // pas l'élément, sinon la liste de son parent disparaît avant le second.
                                if let Some(h) = pending.get_value() { h.clear(); pending.set_value(None); }
                                if !dbl { p.run(idx()); return; }
                                if e.detail() > 1 { return; }
                                let i = idx();
                                pending.set_value(set_timeout_with_handle(move || {
                                    // Liste redessinée entre-temps (glisser, ordre) : plus rien à choisir.
                                    if pending.try_set_value(None).is_none() { p.try_run(i); }
                                }, std::time::Duration::from_millis(DOUBLE_CLICK_MS)).ok());
                            }
                            on:contextmenu=move |e| { menu_on.set(Some(key.get_value())); ctx(e, key.get_value()) }
                            on:keydown=move |e: leptos::ev::KeyboardEvent| {
                                if e.target() != e.current_target() { return; }
                                match e.key().as_str() {
                                    // Touche prise par la liste : pas un raccourci de l'éditeur (Suppr
                                    // retirerait aussi l'élément choisi dans la page).
                                    "F2" if on_rename.is_some() => { e.prevent_default(); e.stop_propagation(); renaming.set(Some(key.get_value())) }
                                    "Delete" | "Backspace" if can_remove() => { e.prevent_default(); e.stop_propagation(); if let Some(r) = on_remove { r.run(idx()) } }
                                    "Enter" | " " => { e.prevent_default(); e.stop_propagation(); if let Some(p) = on_pick { p.run(idx()) } }
                                    _ => {}
                                }
                            }>
                            {on_move.map(|m| crate::sortable::grip(ui, m))}
                            <span class="items-thumb" class:has-img=row.with_value(|r| r.thumb.is_some())
                                on:dblclick=move |e: leptos::ev::MouseEvent| if let Some(t) = on_thumb { e.stop_propagation(); t.run(idx()) }>
                                {row.with_value(|r| match r.thumb.clone() {
                                    Some(src) => view! { <img alt="" src=src/> }.into_any(),
                                    None => (r.icon)(),
                                })}
                            </span>
                            {move || if renamed() {
                                inline_input("items-rename", row.with_value(|r| r.name.clone()), ui.now("items-rename-help", &[]), None,
                                    Callback::new(move |v: Option<String>| {
                                        renaming.try_set(None);
                                        if let (Some(v), Some(f)) = (v, on_rename) {
                                            let v = v.trim().to_string();
                                            if !v.is_empty() && v != row.with_value(|r| r.name.clone()) { f.run((idx(), v)) }
                                        }
                                    }))
                            } else {
                                view! {
                                    <span class="items-name" on:dblclick=move |e: leptos::ev::MouseEvent| if on_rename.is_some() { e.stop_propagation(); renaming.set(Some(key.get_value())) }>
                                        {row.with_value(|r| r.name.clone())}
                                        {row.with_value(|r| r.mark).map(|m| view! { <span class="items-mark">{m}</span> })}
                                    </span>
                                }.into_any()
                            }}
                            {move || if meta_edit() {
                                inline_input("items-meta-edit mono", row.with_value(|r| r.meta.clone()), meta_key.map(|m| ui.now(m, &[])).unwrap_or_default(), meta_list.get_value(),
                                    Callback::new(move |v: Option<String>| {
                                        editing_meta.try_set(None);
                                        if let (Some(v), Some(f)) = (v, on_meta) {
                                            let v = v.trim().to_string();
                                            if v != row.with_value(|r| r.meta.clone()) { f.run((idx(), v)) }
                                        }
                                    }))
                            } else if has_meta && !renamed() {
                                view! {
                                    <span class="items-target" class:mono=row.with_value(|r| r.mono)
                                        class:is-empty=row.with_value(|r| r.meta.is_empty())
                                        title=meta_key.map(|m| ui.t(m))
                                        on:dblclick=move |e: leptos::ev::MouseEvent| if on_meta.is_some() { e.stop_propagation(); editing_meta.set(Some(key.get_value())) }>
                                        // Détail à régler, vide : son nom en gris clair.
                                        {row.with_value(|r| if r.meta.is_empty() { meta_key.map(|m| ui.now(m, &[])).unwrap_or_default() } else { r.meta.clone() })}
                                    </span>
                                }.into_any()
                            } else {
                                ().into_any()
                            }}
                            <span class="items-actions" on:click=|e| e.stop_propagation()>
                                {actions.map(|a| a.run(idx()))}
                                {on_duplicate.map(|d| view! {
                                    <button class="icon-btn icon-btn--small" data-action="items-duplicate" title=ui.t("layers-duplicate") aria-label=ui.t("layers-duplicate")
                                        on:click=move |_| d.run(idx())>{icons::copy()}</button>
                                })}
                                {on_remove.map(|r| view! {
                                    <button class="icon-btn icon-btn--small" data-action="items-remove" title=ui.t("action-remove") aria-label=ui.t("action-remove")
                                        prop:disabled=move || !can_remove() on:click=move |_| r.run(idx())>{icons::trash()}</button>
                                })}
                            </span>
                        </div>
                        {after.map(|a| a.run(idx()))}
                    }
                }
            </For>
            {match (add_key, on_add) {
                (Some(k), Some(f)) => view! {
                    <button class="btn btn--small items-add" data-action=k on:click=move |e| f.run(e)>{icons::plus()}<span>{ui.t(k)}</span></button>
                }.into_any(),
                _ => ().into_any(),
            }}
        </div>
    }
}

thread_local! {
    /// Lien ajouté dont le nom est à saisir une fois la liste redessinée.
    static PENDING_LINK: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Liste de liens (texte, adresse) écrite d'un bloc : menus du site, listes de liens des
/// gabarits. Nom et adresse modifiés sur place (pages proposées par `datalist`), ordre,
/// duplication, retrait, ajout (nom à saisir aussitôt).
pub fn link_list(
    ui: Ui,
    links: Vec<(String, String)>,
    datalist: String,
    write: Callback<Vec<(String, String)>>,
) -> impl IntoView {
    let list = StoredValue::new(links.clone());
    let rows = Signal::stored(
        links
            .iter()
            .enumerate()
            .map(|(i, (label, url))| {
                Row::new(i.to_string(), label.clone(), icons::link)
                    .meta(url.clone())
                    .mono()
            })
            .collect::<Vec<_>>(),
    );
    let edit = move |i: usize, f: &dyn Fn(&mut (String, String))| {
        let mut all = list.get_value();
        if let Some(x) = all.get_mut(i) {
            f(x);
        }
        write.run(all);
    };
    let renaming = RwSignal::new(PENDING_LINK.with(|p| p.borrow_mut().take()));
    view! {
        <ItemList list="menu-links" title="menus-links" rows=rows renaming=renaming
            add_key="menus-add" on_add=Callback::new(move |_| {
                let mut all = list.get_value();
                all.push((ui.now("menus-new", &[]), "/".into()));
                PENDING_LINK.with(|p| *p.borrow_mut() = Some((all.len() - 1).to_string()));
                write.run(all);
            })
            on_rename=Callback::new(move |(i, v): (usize, String)| edit(i, &|x| x.0 = v.clone()))
            on_meta=Callback::new(move |(i, v): (usize, String)| edit(i, &|x| x.1 = v.clone()))
            meta_key="menus-url" meta_list=datalist
            on_duplicate=Callback::new(move |i: usize| {
                let mut all = list.get_value();
                if let Some(x) = all.get(i).cloned() {
                    all.insert(i + 1, x);
                    write.run(all);
                }
            })
            on_remove=Callback::new(move |i: usize| {
                let mut all = list.get_value();
                if i < all.len() {
                    all.remove(i);
                    write.run(all);
                }
            })
            on_move=Callback::new(move |(from, to): (usize, usize)| write.run(crate::sortable::moved(list.get_value(), from, to)))/>
    }
}
