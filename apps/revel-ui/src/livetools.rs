//! Réglages des outils vivants (D-158) : horloge (`data-revel-clock`) et toile de pixels
//! (`data-revel-pixels`). Leurs options sont des mots dans la valeur de l'attribut, réglés ici.

use crate::Ui;
use crate::editor::Ed;
use leptos::prelude::*;
use revel_edit::{Command, Target};
use revel_model::Attr;

/// Options d'un outil : mots seuls (`seconds`) et réglages (`size=7`), dans l'ordre écrit.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct Opts(Vec<String>);

impl Opts {
    pub(crate) fn parse(v: &str) -> Self {
        Opts(v.split_whitespace().map(str::to_string).collect())
    }
    pub(crate) fn has(&self, w: &str) -> bool {
        self.0.iter().any(|x| x == w)
    }
    pub(crate) fn get(&self, k: &str) -> Option<String> {
        let pre = format!("{k}=");
        self.0
            .iter()
            .find_map(|x| x.strip_prefix(&pre).map(str::to_string))
    }
    /// Mot seul ajouté ou retiré.
    pub(crate) fn flag(mut self, w: &str, on: bool) -> Self {
        self.0.retain(|x| x != w);
        if on {
            self.0.push(w.to_string());
        }
        self
    }
    /// Un seul mot parmi `group` (aucun : `None`).
    pub(crate) fn one_of(mut self, group: &[&str], w: Option<&str>) -> Self {
        self.0.retain(|x| !group.contains(&x.as_str()));
        if let Some(w) = w {
            self.0.insert(0, w.to_string());
        }
        self
    }
    /// Réglage écrit (sans espace) ou retiré.
    pub(crate) fn set(mut self, k: &str, v: Option<String>) -> Self {
        let pre = format!("{k}=");
        self.0.retain(|x| !x.starts_with(&pre));
        if let Some(v) = v {
            let v: String = v.chars().filter(|c| !c.is_whitespace()).collect();
            if !v.is_empty() {
                self.0.push(format!("{k}={v}"));
            }
        }
        self
    }
    pub(crate) fn text(&self) -> String {
        self.0.join(" ")
    }
}

fn value(attrs: &[Attr], name: &str) -> Option<String> {
    attrs
        .iter()
        .find(|a| a.name == name)
        .map(|a| a.value.clone().unwrap_or_default())
}

fn writer(ui: Ui, ed: Ed, at: Target, name: &'static str) -> impl Fn(Opts) + Copy + 'static {
    let at = StoredValue::new(at);
    move |o: Opts| {
        ed.apply(
            ui,
            Command::SetAttr {
                at: at.get_value(),
                name: name.into(),
                value: Some(o.text()),
            },
            false,
        )
    }
}

/// Interrupteur d'une ligne de réglages.
fn switch_line(
    ui: Ui,
    key: &'static str,
    help: &'static str,
    on: bool,
    toggle: impl Fn(bool) + 'static,
) -> impl IntoView {
    view! {
        <label class="view-line" data-opt=key>
            <span title=move || if help.is_empty() { String::new() } else { ui.tx(help, &[]) }>{ui.t(key)}</span>
            <span class="switch">
                <input type="checkbox" prop:checked=on on:change=move |e| toggle(event_target_checked(&e))/>
                <span class="switch-track"></span>
            </span>
        </label>
    }
}

/// Villes proposées pour le fuseau de l'horloge (D-217) : nom IANA ; « Autre ville… » en saisit
/// un autre.
const ZONES: &[&str] = &[
    "Europe/Paris",
    "Europe/London",
    "Europe/Berlin",
    "America/New_York",
    "America/Chicago",
    "America/Los_Angeles",
    "America/Toronto",
    "America/Mexico_City",
    "America/Sao_Paulo",
    "Africa/Casablanca",
    "Asia/Dubai",
    "Asia/Kolkata",
    "Asia/Singapore",
    "Asia/Hong_Kong",
    "Asia/Shanghai",
    "Asia/Tokyo",
    "Asia/Seoul",
    "Australia/Sydney",
    "Pacific/Auckland",
];

/// Langues proposées pour les noms de jours et de mois (D-217).
const LANGS: &[&str] = &[
    "en", "fr", "de", "es", "it", "pt", "nl", "pl", "ru", "tr", "ja", "ko", "zh", "hi", "id", "ar",
];

/// Ville d'un fuseau IANA (`America/New_York` -> « New York »).
fn zone_city(z: &str) -> String {
    z.rsplit('/').next().unwrap_or(z).replace('_', " ")
}

/// Décalage du fuseau maintenant (« UTC+1 »), lu par le navigateur.
fn zone_offset(z: &str) -> String {
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &"timeZone".into(), &z.into());
    let _ = js_sys::Reflect::set(&opts, &"timeZoneName".into(), &"shortOffset".into());
    let f = js_sys::Intl::DateTimeFormat::new(&js_sys::Array::of1(&"en".into()), &opts);
    let parts = f.format_to_parts(&js_sys::Date::new_0());
    parts
        .iter()
        .find_map(|p| {
            let kind = js_sys::Reflect::get(&p, &"type".into()).ok()?.as_string()?;
            (kind == "timeZoneName")
                .then(|| js_sys::Reflect::get(&p, &"value".into()).ok()?.as_string())
                .flatten()
        })
        .map(|v| v.replace("GMT", "UTC"))
        .map(|v| {
            if v == "UTC" {
                "UTC+0".into()
            } else {
                v.replace('-', "−")
            }
        })
        .unwrap_or_default()
}

/// Valeur que l'horloge affiche maintenant, comme le script du site (`clock.rs`).
fn clock_now(o: &Opts, page_lang: &str) -> String {
    let opts = js_sys::Object::new();
    let set = |k: &str, v: &str| {
        let _ = js_sys::Reflect::set(&opts, &k.into(), &v.into());
    };
    if let Some(z) = o.get("tz") {
        set("timeZone", &z);
    }
    let time = |set: &dyn Fn(&str, &str)| {
        set("hour", "numeric");
        if !o.has("nominutes") {
            set("minute", "2-digit");
            if o.has("seconds") {
                set("second", "2-digit");
            }
        }
        let _ = js_sys::Reflect::set(&opts, &"hour12".into(), &o.has("12h").into());
    };
    let date = |set: &dyn Fn(&str, &str)| {
        if o.has("weekday") {
            set("weekday", "long");
        }
        set("day", "numeric");
        let m = o.get("month").unwrap_or_else(|| "long".into());
        if m != "none" {
            set("month", &m);
        }
        if o.has("year") {
            set("year", "numeric");
        }
    };
    if o.has("yearonly") {
        set("year", "numeric");
    } else if o.has("date") {
        date(&set);
    } else if o.has("both") {
        date(&set);
        time(&set);
    } else {
        time(&set);
    }
    let lang = o.get("lang").unwrap_or_else(|| page_lang.to_string());
    let f = js_sys::Intl::DateTimeFormat::new(&js_sys::Array::of1(&lang.into()), &opts);
    f.format()
        .call1(&wasm_bindgen::JsValue::NULL, &js_sys::Date::new_0())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

/// Horloge (D-158, D-217) : heure, date, les deux ou l'année seule ; secondes, 12 heures ; jour de
/// la semaine, année, mois ; fuseau d'une ville ; langue ; texte écrit dans la page (sans script).
/// La valeur actuelle est montrée en tête.
pub fn clock_settings(ui: Ui, ed: Ed, at: &Target, attrs: &[Attr]) -> Option<AnyView> {
    let o = Opts::parse(&value(attrs, "data-revel-clock")?);
    let write = writer(ui, ed, at.clone(), "data-revel-clock");
    let target = StoredValue::new(at.clone());
    let kinds = ["time", "date", "both", "yearonly"];
    let kind = kinds
        .iter()
        .copied()
        .find(|k| *k != "time" && o.has(k))
        .unwrap_or("time");
    let time = matches!(kind, "time" | "both");
    let date = matches!(kind, "date" | "both");
    let month = o.get("month").unwrap_or_else(|| "long".into());
    let page_lang = ed
        .doc
        .with_untracked(|d| d.as_ref().map(|d| d.default_locale.clone()))
        .unwrap_or_else(|| "en".into());
    // Valeur affichée, rafraîchie chaque seconde.
    let now = RwSignal::new(clock_now(&o, &page_lang));
    {
        let (o, l) = (o.clone(), page_lang.clone());
        let h = set_interval_with_handle(
            move || {
                if !now.is_disposed() {
                    now.set(clock_now(&o, &l));
                }
            },
            std::time::Duration::from_millis(1000),
        );
        if let Ok(h) = h {
            on_cleanup(move || h.clear());
        }
    }
    // Texte écrit dans la page : montré avant le script et aux moteurs de recherche.
    let fallback = ed
        .doc
        .with_untracked(|d| {
            revel_edit::address::node(d.as_ref()?, at)
                .ok()
                .map(revel_edit::make::text_of)
        })
        .unwrap_or_default();
    let set_fallback = move |v: String| {
        let cmd = ed.doc.with_untracked(|d| {
            revel_edit::make::rename_link_item(d.as_ref()?, &target.get_value(), v.trim()).ok()
        });
        if let Some(c) = cmd {
            ed.apply(ui, c, false);
        }
    };
    let tz = o.get("tz");
    let lang = o.get("lang");
    let (o1, o2, o3, o4, o5, o6, o7, o8) = (
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
    );
    let row = |key: &'static str, here: bool, help: &'static str, control: AnyView| {
        view! {
            <div class="style-row" data-opt=key>
                <span class="style-label" class:is-here=here title=move || if help.is_empty() { String::new() } else { ui.tx(help, &[]) }>
                    <span class="style-label-text">{ui.t(key)}</span>
                </span>
                <div class="style-control">{control}</div>
            </div>
        }
    };
    let sw = |on: bool, toggle: Box<dyn Fn(bool)>| {
        view! {
            <label class="switch">
                <input type="checkbox" prop:checked=on on:change=move |e| toggle(event_target_checked(&e))/>
                <span class="switch-track"></span>
            </label>
        }
        .into_any()
    };
    let zone_now = tz.clone();
    let zones = view! {
        <div class="select">
            <select class="input" data-opt="tz" aria-label=ui.t("clock-zone") on:change=move |e| {
                let v = event_target_value(&e);
                let o = o7.clone();
                match v.as_str() {
                    "" => write(o.set("tz", None)),
                    "__other" => ui.ask.set(Some(crate::dialog::Ask::input(
                        ui.now("clock-zone-other", &[]),
                        ui.now("clock-zone-other-label", &[]),
                        "Europe/Paris".into(),
                        ui.now("action-save", &[]),
                        move |z: String| {
                            let z = z.trim().to_string();
                            if !z.is_empty() { write(o.clone().set("tz", Some(z))) }
                        },
                    ).with_check(move |z: &str| {
                        (!valid_zone(z.trim())).then(|| ui.now("clock-zone-unknown", &[]))
                    }))),
                    z => write(o.set("tz", Some(z.to_string()))),
                }
            }>
                <option value="" prop:selected=zone_now.is_none()>{ui.t("clock-zone-visitor")}</option>
                {ZONES.iter().map(|z| {
                    let label = format!("{} · {}", zone_city(z), zone_offset(z));
                    view! { <option value=*z prop:selected=zone_now.as_deref() == Some(*z)>{label}</option> }
                }).collect_view()}
                {zone_now.clone().filter(|z| !ZONES.contains(&z.as_str())).map(|z| {
                    let label = format!("{} · {}", zone_city(&z), zone_offset(&z));
                    view! { <option value=z.clone() prop:selected=true>{label}</option> }
                })}
                <option value="__other">{ui.t("clock-zone-other")}</option>
            </select>
        </div>
    }
    .into_any();
    let lang_now = lang.clone();
    let langs = view! {
        <div class="select">
            <select class="input" data-opt="lang" aria-label=ui.t("clock-lang") on:change=move |e| {
                let v = event_target_value(&e);
                write(o8.clone().set("lang", (!v.is_empty()).then_some(v)))
            }>
                <option value="" prop:selected=lang_now.is_none()>{ui.t("clock-lang-page")}</option>
                {LANGS.iter().map(|l| view! {
                    <option value=*l prop:selected=lang_now.as_deref() == Some(*l)>{revel_model::language_name(l)}</option>
                }).collect_view()}
            </select>
        </div>
    }
    .into_any();
    Some(
        view! {
            <div class="insp-group" data-role="clock">
                <p class="panel-title tool-head" title=ui.t("insert-help-clock")>{crate::icons::clock()}<span>{ui.t("insert-clock")}</span>
                    <span class="clock-now" title=ui.t("clock-now-help")>{move || now.get()}</span></p>
                {row("clock-show", kind != "time", "", view! {
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("clock-show")>
                        {[("time", "clock-time"), ("date", "clock-date"), ("both", "clock-both"), ("yearonly", "clock-yearonly")].into_iter().map(|(v, k)| {
                            let on = v == kind;
                            let o = o1.clone();
                            view! {
                                <button role="radio" data-kind=v class:is-on=on aria-checked=on.to_string()
                                    title=move || if v == "yearonly" { ui.tx("clock-yearonly-help", &[]) } else { String::new() }
                                    on:click=move |_| if !on { write(o.clone().one_of(&kinds, (v != "time").then_some(v))) }>
                                    <span>{ui.t(k)}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                }.into_any())}
                {time.then(|| view! {
                    {row("clock-seconds", o.has("seconds"), "", sw(o.has("seconds"), Box::new(move |on| write(o2.clone().flag("seconds", on)))))}
                    {row("clock-12h", o.has("12h"), "", sw(o.has("12h"), Box::new(move |on| write(o3.clone().flag("12h", on)))))}
                })}
                {date.then(|| view! {
                    {row("clock-weekday", o.has("weekday"), "", sw(o.has("weekday"), Box::new(move |on| write(o4.clone().flag("weekday", on)))))}
                    {row("clock-year", o.has("year"), "", sw(o.has("year"), Box::new(move |on| write(o5.clone().flag("year", on)))))}
                    {row("clock-month", o.get("month").is_some(), "", view! {
                        <div class="select">
                            <select class="input" data-opt="month" aria-label=ui.t("clock-month") on:change=move |e| {
                                let v = event_target_value(&e);
                                write(o6.clone().set("month", (v != "long").then_some(v)))
                            }>
                                {[("long", "clock-month-long"), ("short", "clock-month-short"), ("numeric", "clock-month-numeric"), ("none", "clock-month-none")]
                                    .into_iter().map(|(v, k)| view! { <option value=v prop:selected=month == v>{ui.t(k)}</option> }).collect_view()}
                            </select>
                        </div>
                    }.into_any())}
                })}
                {row("clock-zone", tz.is_some(), "clock-zone-help", zones)}
                {row("clock-lang", lang.is_some(), "clock-lang-help", langs)}
                {row("clock-fallback", false, "clock-fallback-help", view! {
                    <input class="input" data-opt="fallback" aria-label=ui.t("clock-fallback") prop:value=fallback.clone()
                        on:change=move |e| set_fallback(event_target_value(&e))/>
                }.into_any())}
            </div>
        }
        .into_any(),
    )
}

/// Ligne de réglage (libellé à gauche, contrôle à droite), réglé ici en bleu.
fn opt_row(ui: Ui, key: &'static str, here: bool, help: &'static str, control: AnyView) -> AnyView {
    view! {
        <div class="style-row" data-opt=key>
            <span class="style-label" class:is-here=here title=move || if help.is_empty() { String::new() } else { ui.tx(help, &[]) }>
                <span class="style-label-text">{ui.t(key)}</span>
            </span>
            <div class="style-control">{control}</div>
        </div>
    }
    .into_any()
}

fn opt_switch(on: bool, toggle: impl Fn(bool) + 'static) -> AnyView {
    view! {
        <label class="switch">
            <input type="checkbox" prop:checked=on on:change=move |e| toggle(event_target_checked(&e))/>
            <span class="switch-track"></span>
        </label>
    }
    .into_any()
}

fn opt_number(
    value: Option<String>,
    placeholder: &'static str,
    unit: &'static str,
    label: String,
    set: impl Fn(String) + 'static,
) -> AnyView {
    view! {
        <div class="nbox has-units">
            <input class="nbox-input" inputmode="decimal" placeholder=placeholder aria-label=label
                prop:value=value.unwrap_or_default() on:change=move |e| set(event_target_value(&e))/>
            <span class="nbox-suffix">{unit}</span>
        </div>
    }
    .into_any()
}

/// Nombre positif écrit (virgule acceptée), sinon `None`.
fn positive(t: &str, max: f64) -> Option<String> {
    t.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| *v >= 0.0)
        .map(|v| revel_style::values::fmt_num(v.min(max)))
}

/// Défilement de côté (D-217) : sens, longueur, position épinglée, lissage, arrêt sur un
/// élément, barre de progression, téléphones, écart.
pub fn hscroll_settings(ui: Ui, ed: Ed, at: &Target, attrs: &[Attr]) -> Option<AnyView> {
    let o = Opts::parse(&value(attrs, revel_model::HSCROLL_ATTR)?);
    let write = writer(ui, ed, at.clone(), revel_model::HSCROLL_ATTR);
    let target = StoredValue::new(at.clone());
    let node = ed
        .doc
        .with_untracked(|d| revel_edit::address::node(d.as_ref()?, at).ok().cloned());
    let gap = node.as_ref().and_then(|n| ed.base_value(n, "gap"));
    let node = StoredValue::new(node);
    let right = o.get("dir").as_deref() == Some("right");
    let len = o.get("len");
    let phone = o.get("phone").unwrap_or_else(|| "swipe".into());
    let (o1, o2, o3, o4, o5, o6, o7) = (
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
    );
    let lens = [
        ("", "hscroll-len-content"),
        ("200vh", "hscroll-len-2"),
        ("300vh", "hscroll-len-3"),
        ("400vh", "hscroll-len-4"),
    ];
    let len_now = len.clone().unwrap_or_default();
    Some(
        view! {
            <div class="insp-group" data-role="hscroll">
                <p class="panel-title tool-head" title=ui.t("insert-help-hscroll")>{crate::icons::hscroll()}<span>{ui.t("insert-hscroll")}</span></p>
                {opt_row(ui, "hscroll-dir", right, "", view! {
                    <div class="seg" role="radiogroup" aria-label=ui.t("hscroll-dir")>
                        {[("", "hscroll-dir-left", crate::icons::arrow_left as fn() -> AnyView), ("right", "hscroll-dir-right", crate::icons::arrow_right)].into_iter().map(|(v, k, ic)| {
                            let on = (v == "right") == right;
                            let o = o1.clone();
                            view! {
                                <button role="radio" data-dir=v class:is-on=on && right class:is-implied=on && !right aria-checked=on.to_string()
                                    title=ui.t(k) aria-label=ui.t(k)
                                    on:click=move |_| if !on { write(o.clone().set("dir", (!v.is_empty()).then(|| v.to_string()))) }>{ic()}</button>
                            }
                        }).collect_view()}
                    </div>
                }.into_any())}
                {opt_row(ui, "hscroll-len", len.is_some(), "hscroll-len-help", view! {
                    <div class="select">
                        <select class="input" data-opt="len" aria-label=ui.t("hscroll-len") on:change=move |e| {
                            let v = event_target_value(&e);
                            write(o2.clone().set("len", (!v.is_empty()).then_some(v)))
                        }>
                            {lens.into_iter().map(|(v, k)| view! { <option value=v prop:selected=len_now == v>{ui.t(k)}</option> }).collect_view()}
                            {(!len_now.is_empty() && !lens.iter().any(|(v, _)| *v == len_now)).then(|| view! { <option value=len_now.clone() prop:selected=true>{len_now.clone()}</option> })}
                        </select>
                    </div>
                }.into_any())}
                {opt_row(ui, "hscroll-top", o.get("top").is_some(), "hscroll-top-help",
                    opt_number(o.get("top"), "0", "px", ui.now("hscroll-top", &[]), move |v| {
                        let t = v.trim().to_lowercase();
                        let val = if t == "center" || t == "centre" { Some("center".to_string()) } else { positive(&t, 2000.0).filter(|n| n != "0") };
                        write(o3.clone().set("top", val))
                    }))}
                {opt_row(ui, "hscroll-smooth", o.get("smooth").is_some(), "hscroll-smooth-help",
                    opt_number(o.get("smooth"), "0", "s", ui.now("hscroll-smooth", &[]), move |v| {
                        write(o4.clone().set("smooth", positive(&v, 3.0).filter(|n| n != "0")))
                    }))}
                {opt_row(ui, "hscroll-snap", o.has("snap"), "hscroll-snap-help", opt_switch(o.has("snap"), move |on| write(o5.clone().flag("snap", on))))}
                {opt_row(ui, "hscroll-progress", o.has("progress"), "hscroll-progress-help", opt_switch(o.has("progress"), move |on| write(o6.clone().flag("progress", on))))}
                {opt_row(ui, "hscroll-phone", o.get("phone").is_some(), "hscroll-phone-help", view! {
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("hscroll-phone")>
                        {[("same", "hscroll-phone-same"), ("swipe", "hscroll-phone-swipe"), ("stack", "hscroll-phone-stack")].into_iter().map(|(v, k)| {
                            let on = phone == v;
                            let o = o7.clone();
                            view! {
                                <button role="radio" data-phone=v class:is-on=on aria-checked=on.to_string()
                                    on:click=move |_| if !on { write(o.clone().set("phone", (v != "swipe").then(|| v.to_string()))) }>
                                    <span>{ui.t(k)}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                }.into_any())}
                {opt_row(ui, "hscroll-gap", gap.is_some(), "", opt_number(gap.map(|g| g.trim_end_matches("px").to_string()), "24", "px", ui.now("hscroll-gap", &[]), move |v| {
                    let Some(n) = node.get_value() else { return };
                    ed.set_props(ui, target.get_value(), n, vec![("gap".to_string(), positive(&v, 400.0).map(|g| format!("{g}px")))]);
                }))}
            </div>
        }
        .into_any(),
    )
}

/// Zone de glisser (D-217) : ses éléments (liste), puis les réglages qui valent pour chacun :
/// sens, bord élastique, élan, collisions, retour, premier plan, inclinaison au hasard. Un
/// élément les change dans Effets › Glisser.
pub fn dragzone_settings(ui: Ui, ed: Ed, at: &Target, attrs: &[Attr]) -> Option<AnyView> {
    let o = Opts::parse(&value(attrs, revel_model::DRAGZONE_ATTR)?);
    let write = writer(ui, ed, at.clone(), revel_model::DRAGZONE_ATTR);
    let axis = o.get("axis").unwrap_or_default();
    let (o1, o2, o3, o4, o5, o6, o7) = (
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
        o.clone(),
    );
    let at2 = at.clone();
    Some(
        view! {
            <div class="insp-group" data-role="dragzone">
                <p class="panel-title tool-head" title=ui.t("insert-help-dragzone")>{crate::icons::dragzone()}<span>{ui.t("insert-dragzone")}</span></p>
                <crate::items::ItemsList at=at2 ticker=true/>
                <p class="panel-title" title=ui.t("dragzone-all-help")>{ui.t("dragzone-all")}</p>
                {opt_row(ui, "drag-axis", !axis.is_empty(), "", view! {
                    <div class="seg seg--small" role="radiogroup" aria-label=ui.t("drag-axis")>
                        {[("", "drag-axis-free"), ("x", "drag-axis-x"), ("y", "drag-axis-y")].into_iter().map(|(v, k)| {
                            let on = axis == v;
                            let o = o1.clone();
                            view! {
                                <button role="radio" data-axis=v class:is-on=on && !v.is_empty() class:is-implied=on && v.is_empty() aria-checked=on.to_string()
                                    on:click=move |_| if !on { write(o.clone().set("axis", (!v.is_empty()).then(|| v.to_string()))) }>
                                    <span>{ui.t(k)}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                }.into_any())}
                {opt_row(ui, "drag-elastic", o.get("elastic").is_some(), "drag-elastic-help",
                    opt_number(o.get("elastic"), "0", "%", ui.now("drag-elastic", &[]), move |v| {
                        write(o2.clone().set("elastic", positive(&v, 100.0).filter(|n| n != "0")))
                    }))}
                {opt_row(ui, "drag-momentum", o.has("momentum"), "drag-momentum-help", opt_switch(o.has("momentum"), move |on| write(o3.clone().flag("momentum", on))))}
                {opt_row(ui, "drag-collide", o.has("collide"), "drag-collide-help", opt_switch(o.has("collide"), move |on| write(o4.clone().flag("collide", on))))}
                {opt_row(ui, "drag-back", o.has("back"), "drag-back-help", opt_switch(o.has("back"), move |on| write(o5.clone().flag("back", on))))}
                {opt_row(ui, "dragzone-front", o.has("front"), "dragzone-front-help", opt_switch(o.has("front"), move |on| write(o6.clone().flag("front", on))))}
                {opt_row(ui, "dragzone-tilt", o.get("tilt").is_some(), "dragzone-tilt-help",
                    opt_number(o.get("tilt"), "0", "°", ui.now("dragzone-tilt", &[]), move |v| {
                        write(o7.clone().set("tilt", positive(&v, 45.0).filter(|n| n != "0")))
                    }))}
            </div>
        }
        .into_any(),
    )
}

/// Fuseau IANA connu du navigateur.
fn valid_zone(z: &str) -> bool {
    if z.is_empty() {
        return false;
    }
    let f = js_sys::Function::new_with_args(
        "z",
        "try{new Intl.DateTimeFormat('en',{timeZone:z});return true}catch(e){return false}",
    );
    f.call1(&wasm_bindgen::JsValue::NULL, &z.into())
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Toile de pixels : dessin ou traînée, taille et couleur des pixels, au survol ou en appuyant,
/// durée de la traînée.
pub fn pixels_settings(ui: Ui, ed: Ed, at: &Target, attrs: &[Attr]) -> Option<AnyView> {
    let o = Opts::parse(&value(attrs, "data-revel-pixels")?);
    let write = writer(ui, ed, at.clone(), "data-revel-pixels");
    let draw = o.has("draw");
    let size = o.get("size").unwrap_or_else(|| "20".into());
    let fade = o.get("fade").unwrap_or_else(|| "1".into());
    let color = o.get("color");
    let sx = crate::styles::Sx::new(ui, ed);
    let (o1, o2, o3, o4, o5) = (o.clone(), o.clone(), o.clone(), o.clone(), o.clone());
    let num = |t: String, max: f64| {
        t.trim()
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|v| *v > 0.0)
            .map(|v| revel_style::values::fmt_num(v.min(max)))
    };
    let c1 = color.clone();
    Some(
        view! {
            <div class="insp-group" data-role="pixels">
                <p class="panel-title" title=ui.t("insert-help-pixels")>{ui.t("insert-pixels")}</p>
                <div class="seg seg--small" role="radiogroup" aria-label=ui.t("pixels-mode")>
                    {[("trail", "pixels-trail", "pixels-trail-help"), ("draw", "pixels-draw", "pixels-draw-help")].into_iter().map(|(v, k, h)| {
                        let on = (v == "draw") == draw;
                        let o = o1.clone();
                        view! {
                            <button role="radio" data-mode=v class:is-on=on aria-checked=on.to_string() title=ui.t(h)
                                on:click=move |_| if !on { write(o.clone().one_of(&["draw", "trail"], Some(v))) }>
                                <span>{ui.t(k)}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>
                <div class="style-row" title=ui.t("pixels-size-help")>
                    <span class="style-label"><span class="style-label-text">{ui.t("pixels-size")}</span></span>
                    <div class="style-control">
                        <div class="nbox has-units">
                            <input class="nbox-input" type="text" inputmode="decimal" data-opt="size" prop:value=size
                                on:change=move |e| if let Some(v) = num(event_target_value(&e), 400.0) { write(o2.clone().set("size", Some(v))) }/>
                            <span class="nbox-suffix" aria-hidden="true">"px"</span>
                        </div>
                    </div>
                </div>
                <div class="style-row">
                    <span class="style-label"><span class="style-label-text">{ui.t("pixels-color")}</span></span>
                    <div class="style-control">
                        <crate::styles::ColorInput sx
                            value=Signal::derive(move || c1.clone())
                            hint=Signal::derive(|| "#000000".to_string())
                            resolved=Signal::derive(move || color.clone().unwrap_or_else(|| "#000000".into()))
                            on_preview=Callback::new(|_: String| {})
                            on_commit=Callback::new(move |v: Option<String>| write(o3.clone().set("color", v)))
                            label="pixels-color"/>
                    </div>
                </div>
                {switch_line(ui, "pixels-click", "pixels-click-help", o.has("click"), move |on| write(o4.clone().flag("click", on)))}
                {(!draw).then(|| view! {
                    <div class="style-row" title=ui.t("pixels-fade-help")>
                        <span class="style-label"><span class="style-label-text">{ui.t("pixels-fade")}</span></span>
                        <div class="style-control">
                            <div class="nbox has-units">
                                <input class="nbox-input" type="text" inputmode="decimal" data-opt="fade" prop:value=fade
                                    on:change=move |e| if let Some(v) = num(event_target_value(&e), 30.0) { write(o5.clone().set("fade", (v != "1").then_some(v))) }/>
                                <span class="nbox-suffix" aria-hidden="true">"s"</span>
                            </div>
                        </div>
                    </div>
                })}
            </div>
        }
        .into_any(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        let o = Opts::parse("draw size=7 color=rgb(0,0,0) click");
        assert!(o.has("draw") && o.has("click"));
        assert_eq!(o.get("size").as_deref(), Some("7"));
        let o = o
            .one_of(&["draw", "trail"], Some("trail"))
            .set("color", Some("rgb(1, 2, 3)".into()))
            .flag("click", false);
        assert_eq!(o.text(), "trail size=7 color=rgb(1,2,3)");
        assert_eq!(
            Opts::parse("date year")
                .one_of(&["time", "date", "both"], None)
                .text(),
            "year"
        );
    }
}
