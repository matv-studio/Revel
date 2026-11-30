//! Courbe d'une animation (audit 1.0 § 6, D-211, maquette validée le 30/11/2026) : un bouton
//! qui montre la courbe et son nom ; il ouvre une fenêtre « Ease / Spring ». Ease : courbes
//! prêtes à l'emploi et courbe libre (deux poignées à glisser, quatre nombres) ; Spring :
//! durée et rebond, comme Framer. Valeurs écrites : nom d'une courbe (`smooth`…),
//! `cubic-bezier(x1,y1,x2,y2)` ou `spring(durée,rebond)` (lues par `animations.js`).

use crate::Ui;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// Courbes prêtes à l'emploi : valeur, clé du nom, points de contrôle (`None` : linéaire).
pub const PRESETS: &[(&str, &str, Option<[f64; 4]>)] = &[
    ("smooth", "anim-ease-smooth", Some([0.22, 1.0, 0.36, 1.0])),
    (
        "ease-out",
        "anim-ease-ease-out",
        Some([0.33, 1.0, 0.68, 1.0]),
    ),
    ("ease", "anim-ease-ease", Some([0.65, 0.0, 0.35, 1.0])),
    ("ease-in", "anim-ease-ease-in", Some([0.32, 0.0, 0.67, 0.0])),
    ("bounce", "anim-ease-bounce", Some([0.34, 1.56, 0.64, 1.0])),
    ("linear", "anim-ease-linear", None),
];

/// Courbe lue dans une valeur.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Curve {
    Preset(usize),
    Bezier([f64; 4]),
    /// Durée (s), rebond (0 à 1).
    Spring(f64, f64),
}

impl Curve {
    pub fn parse(v: &str) -> Curve {
        let v = v.trim();
        if let Some(i) = PRESETS.iter().position(|(k, _, _)| *k == v) {
            return Curve::Preset(i);
        }
        let args = |inner: &str| -> Vec<f64> {
            inner
                .split(',')
                .filter_map(|x| x.trim().parse::<f64>().ok())
                .collect()
        };
        if let Some(inner) = v
            .strip_prefix("cubic-bezier(")
            .and_then(|x| x.strip_suffix(')'))
        {
            let a = args(inner);
            if a.len() == 4 {
                return Curve::Bezier([a[0], a[1], a[2], a[3]]);
            }
        }
        if let Some(inner) = v.strip_prefix("spring(").and_then(|x| x.strip_suffix(')')) {
            let a = args(inner);
            if a.len() == 2 {
                return Curve::Spring(a[0], a[1] / 100.0);
            }
        }
        Curve::Preset(0)
    }

    pub fn value(&self) -> String {
        let n = |x: f64| {
            let s = format!("{:.2}", x);
            let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
            if s.is_empty() || s == "-0" {
                "0".into()
            } else {
                s
            }
        };
        match self {
            Curve::Preset(i) => PRESETS[*i].0.to_string(),
            Curve::Bezier([a, b, c, d]) => {
                // Mêmes points qu'une courbe prête : son nom.
                if let Some((k, _, _)) = PRESETS.iter().find(|(_, _, p)| {
                    p.is_some_and(|p| {
                        [p[0] - a, p[1] - b, p[2] - c, p[3] - d]
                            .iter()
                            .all(|x| x.abs() < 0.005)
                    })
                }) {
                    return k.to_string();
                }
                format!("cubic-bezier({},{},{},{})", n(*a), n(*b), n(*c), n(*d))
            }
            Curve::Spring(t, b) => format!("spring({},{})", n(*t), (b * 100.0).round()),
        }
    }

    /// Points de contrôle (courbe linéaire : diagonale).
    pub fn points(&self) -> Option<[f64; 4]> {
        match self {
            Curve::Preset(i) => Some(PRESETS[*i].2.unwrap_or([0.0, 0.0, 1.0, 1.0])),
            Curve::Bezier(p) => Some(*p),
            Curve::Spring(..) => None,
        }
    }
}

/// Réponse d'un ressort amorti sur [0, 1] (mêmes calculs que `animations.js`).
pub fn spring_at(bounce: f64, t: f64) -> f64 {
    let z = (1.0 - bounce.clamp(0.0, 0.95)).max(0.05);
    let w = if z < 1.0 { 4.6 / z } else { 6.6 };
    if z < 1.0 {
        let wd = w * (1.0 - z * z).sqrt();
        1.0 - (-z * w * t).exp() * ((wd * t).cos() + (z * w / wd) * (wd * t).sin())
    } else {
        1.0 - (-w * t).exp() * (1.0 + w * t)
    }
}

/// Tracé SVG de la courbe dans un cadre `w`×`h`, marge `pad` ; la hauteur couvre de `lo` à `hi`.
fn path(c: &Curve, w: f64, h: f64, pad: f64, lo: f64, hi: f64) -> String {
    let x = |v: f64| pad + v * (w - 2.0 * pad);
    let y = |v: f64| h - pad - (v - lo) / (hi - lo) * (h - 2.0 * pad);
    match c.points() {
        Some([a, b, cx, d]) => format!(
            "M{:.1} {:.1} C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}",
            x(0.0),
            y(0.0),
            x(a),
            y(b),
            x(cx),
            y(d),
            x(1.0),
            y(1.0)
        ),
        None => {
            let Curve::Spring(_, b) = c else {
                return String::new();
            };
            (0..=60)
                .map(|i| {
                    let t = f64::from(i) / 60.0;
                    format!(
                        "{}{:.1} {:.1}",
                        if i == 0 { "M" } else { "L" },
                        x(t),
                        y(spring_at(*b, t))
                    )
                })
                .collect::<Vec<_>>()
                .join(" ")
        }
    }
}

/// Bornes verticales d'un graphique (une courbe qui dépasse reste visible).
fn range(c: &Curve) -> (f64, f64) {
    match c.points() {
        Some([_, b, _, d]) => (b.min(d).min(0.0) - 0.05, b.max(d).max(1.0) + 0.05),
        None => (-0.05, 1.3),
    }
}

/// Petit dessin d'une courbe (28 × 16).
pub fn mini(c: &Curve) -> AnyView {
    let (lo, hi) = range(c);
    view! {
        <svg class="curve-mini" viewBox="0 0 28 16" aria-hidden="true">
            <path d=path(c, 28.0, 16.0, 2.0, lo.min(0.0), hi.max(1.0)) fill="none" stroke="currentColor" stroke-width="1.5"/>
        </svg>
    }
    .into_any()
}

/// Nom affiché d'une courbe.
pub fn name(ui: Ui, c: &Curve) -> String {
    match c {
        Curve::Preset(i) => ui.now(PRESETS[*i].1, &[]),
        Curve::Bezier(_) => ui.now("anim-ease-custom", &[]),
        Curve::Spring(..) => ui.now("anim-ease-spring", &[]),
    }
}

thread_local! {
    /// Fenêtre de courbe ouverte (`key` du champ) : gardée quand le réglage est redessiné après une
    /// valeur écrite (courbe prête choisie, poignée relâchée).
    static OPEN: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Bouton et fenêtre de la courbe. `value` : valeur actuelle ; `set` : valeur écrite (une étape
/// d'annulation par geste) ; `on_preview` : joue l'animation ; `field_key` : nom stable du champ (famille
/// d'animation), qui garde la fenêtre ouverte quand le réglage est redessiné.
#[component]
pub fn CurveField(
    value: Signal<String>,
    set: Callback<String>,
    #[prop(optional)] on_preview: Option<Callback<()>>,
    #[prop(optional, into)] field_key: String,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let key = field_key;
    let was_open = !key.is_empty() && OPEN.with(|o| o.borrow().as_deref() == Some(key.as_str()));
    let open = RwSignal::new(was_open);
    // État partagé avec la prochaine instance du champ (même clé).
    Effect::new(move |_| {
        let on = open.get();
        if !key.is_empty() {
            OPEN.with(|o| {
                let mut o = o.borrow_mut();
                if on {
                    *o = Some(key.clone());
                } else if o.as_deref() == Some(key.as_str()) {
                    *o = None;
                }
            });
        }
    });
    let curve = move || Curve::parse(&value.get());
    // Courbe pendant un glisser de poignée (rien d'écrit avant le relâchement).
    let draft = RwSignal::new(None::<Curve>);
    let shown = move || draft.get().unwrap_or_else(curve);
    let field = NodeRef::<leptos::html::Div>::new();
    // Clic ailleurs : fermée.
    let close_outside = move |e: web_sys::MouseEvent| {
        let inside = field
            .get_untracked()
            .zip(e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok()))
            .is_some_and(|(f, t)| f.contains(Some(&t)));
        if !inside {
            open.set(false);
        }
    };
    let handle = window_event_listener(leptos::ev::mousedown, close_outside);
    // Échap, où que soit le focus (le champ touché a pu être redessiné) ; l'éditeur l'ignore tant
    // qu'une fenêtre (`role=dialog`) est ouverte.
    let esc = window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" && open.try_get_untracked() == Some(true) {
            e.stop_propagation();
            open.set(false);
        }
    });
    on_cleanup(move || {
        handle.remove();
        esc.remove();
    });
    let summary = move || match shown() {
        Curve::Spring(t, b) => format!("{} s · {} %", fmt(t), (b * 100.0).round()),
        _ => String::new(),
    };
    let commit = move |c: Curve| {
        draft.set(None);
        let v = c.value();
        if v != value.get_untracked() {
            set.run(v);
        }
    };
    view! {
        <div class="curve-field" node_ref=field>
            <button class="curve-btn" data-action="curve" aria-expanded=move || open.get().to_string()
                on:click=move |_| open.update(|o| *o = !*o)>
                {move || mini(&shown())}
                <span class="curve-name">{move || name(ui, &shown())}</span>
                <span class="curve-sum">{summary}</span>
            </button>
            <Show when=move || open.get()>
                <div class="curve-pop" role="dialog" aria-label=ui.t("anim-ease")>
                    <div class="seg" role="radiogroup">
                        <button role="radio" class:is-on=move || !matches!(shown(), Curve::Spring(..)) data-curve="ease"
                            on:click=move |_| if matches!(curve(), Curve::Spring(..)) { commit(Curve::Preset(0)) }>{ui.t("anim-ease-tab-ease")}</button>
                        <button role="radio" class:is-on=move || matches!(shown(), Curve::Spring(..)) data-curve="spring"
                            on:click=move |_| if !matches!(curve(), Curve::Spring(..)) { commit(Curve::Spring(0.6, 0.25)) }>{ui.t("anim-ease-spring")}</button>
                    </div>
                    // Refaite à chaque valeur écrite, pas pendant un geste (le geste garde sa poignée).
                    {move || match curve() {
                        Curve::Spring(t, b) => spring_view(ui, t, b, draft, commit, on_preview).into_any(),
                        c => ease_view(ui, c, draft, commit).into_any(),
                    }}
                </div>
            </Show>
        </div>
    }
}

fn fmt(x: f64) -> String {
    let s = format!("{x:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Ease : courbes prêtes, graphique à deux poignées, quatre nombres.
fn ease_view(
    ui: Ui,
    c: Curve,
    draft: RwSignal<Option<Curve>>,
    commit: impl Fn(Curve) + Copy + 'static,
) -> impl IntoView {
    const W: f64 = 236.0;
    const H: f64 = 132.0;
    const PAD: f64 = 14.0;
    let p = c.points().unwrap_or([0.0, 0.0, 1.0, 1.0]);
    // Le graphique garde ses bornes pendant un glisser.
    let (lo, hi) = range(&c);
    let (lo, hi) = (lo.min(-0.05), hi.max(1.05));
    let x = move |v: f64| PAD + v * (W - 2.0 * PAD);
    let y = move |v: f64| H - PAD - (v - lo) / (hi - lo) * (H - 2.0 * PAD);
    let svg = NodeRef::<leptos::svg::Svg>::new();
    // Poignée glissée (0 : première, 1 : seconde).
    let drag = StoredValue::new(None::<usize>);
    let at = move |e: &web_sys::PointerEvent| -> Option<(f64, f64)> {
        let el = svg.get_untracked()?;
        let r = el.get_bounding_client_rect();
        let sx = W / r.width();
        let px = (f64::from(e.client_x()) - r.left()) * sx;
        let py = (f64::from(e.client_y()) - r.top()) * sx;
        let vx = ((px - PAD) / (W - 2.0 * PAD)).clamp(0.0, 1.0);
        let vy = lo + (H - PAD - py) / (H - 2.0 * PAD) * (hi - lo);
        Some(((vx * 100.0).round() / 100.0, (vy * 100.0).round() / 100.0))
    };
    let moved = move |e: web_sys::PointerEvent| {
        let Some(k) = drag.get_value() else { return };
        let Some((vx, vy)) = at(&e) else { return };
        let mut q = draft.get_untracked().and_then(|d| d.points()).unwrap_or(p);
        q[k * 2] = vx;
        q[k * 2 + 1] = vy;
        draft.set(Some(Curve::Bezier(q)));
    };
    let up = move |_| {
        if drag.get_value().is_some() {
            drag.set_value(None);
            if let Some(d) = draft.get_untracked() {
                commit(d);
            }
        }
    };
    let cur = move || draft.get().unwrap_or(c);
    let pts = move || cur().points().unwrap_or(p);
    let selected = match c {
        Curve::Preset(i) => Some(i),
        _ => None,
    };
    view! {
        <div class="curve-presets" role="listbox">
            {PRESETS.iter().enumerate().map(|(i, (k, label, _))| {
                let pc = Curve::Preset(i);
                view! {
                    <button class="curve-preset" class:is-on=selected == Some(i) role="option" data-preset=*k
                        aria-selected=(selected == Some(i)).to_string()
                        on:click=move |_| commit(pc)>
                        {mini(&pc)}<span>{ui.t(label)}</span>
                    </button>
                }
            }).collect_view()}
        </div>
        <svg class="curve-graph" node_ref=svg viewBox=format!("0 0 {W} {H}") role="img" aria-label=ui.t("anim-ease-custom")
            on:pointermove=moved on:pointerup=up on:pointercancel=up>
            <path class="curve-guide" d=format!("M{:.1} {:.1} H{:.1} M{:.1} {:.1} H{:.1}", x(0.0), y(0.0), x(1.0), x(0.0), y(1.0), x(1.0))/>
            <path class="curve-arm" d=move || { let q = pts(); format!("M{:.1} {:.1} L{:.1} {:.1} M{:.1} {:.1} L{:.1} {:.1}", x(0.0), y(0.0), x(q[0]), y(q[1]), x(1.0), y(1.0), x(q[2]), y(q[3])) }/>
            <path class="curve-line" d=move || { let q = pts(); format!("M{:.1} {:.1} C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", x(0.0), y(0.0), x(q[0]), y(q[1]), x(q[2]), y(q[3]), x(1.0), y(1.0)) }/>
            {[0usize, 1].into_iter().map(|k| view! {
                <circle class="curve-handle" r="5" data-handle=k
                    cx=move || format!("{:.1}", x(pts()[k * 2])) cy=move || format!("{:.1}", y(pts()[k * 2 + 1]))
                    on:pointerdown=move |e: web_sys::PointerEvent| {
                        e.prevent_default();
                        if let Some(el) = svg.get_untracked() {
                            let _ = el.set_pointer_capture(e.pointer_id());
                        }
                        drag.set_value(Some(k));
                    }/>
            }).collect_view()}
        </svg>
        <div class="curve-nums">
            {(0..4).map(|k| view! {
                <div class="nbox">
                    <input class="nbox-input" inputmode="decimal" aria-label=ui.t(["anim-ease-x1", "anim-ease-y1", "anim-ease-x2", "anim-ease-y2"][k])
                        prop:value=move || fmt(pts()[k])
                        on:change=move |e| {
                            let Ok(v) = event_target_value(&e).trim().replace(',', ".").parse::<f64>() else { return };
                            let mut q = pts();
                            q[k] = if k % 2 == 0 { v.clamp(0.0, 1.0) } else { v.clamp(-1.0, 2.0) };
                            commit(Curve::Bezier(q));
                        }/>
                </div>
            }).collect_view()}
        </div>
    }
}

/// Spring : graphique du ressort, durée, rebond, aperçu.
fn spring_view(
    ui: Ui,
    t: f64,
    b: f64,
    draft: RwSignal<Option<Curve>>,
    commit: impl Fn(Curve) + Copy + 'static,
    on_preview: Option<Callback<()>>,
) -> impl IntoView {
    let row = move |label: &'static str,
                    help: &'static str,
                    key: &'static str,
                    v: f64,
                    min: f64,
                    max: f64,
                    unit: &'static str,
                    make: fn(f64, f64, f64) -> Curve| {
        // Valeur pendant le geste (le trait de progression suit la poignée).
        let live = move || match draft.get() {
            Some(Curve::Spring(t2, b2)) => {
                if key == "time" {
                    t2
                } else {
                    b2 * 100.0
                }
            }
            _ => v,
        };
        let frac = move || ((live() - min) / (max - min)).clamp(0.0, 1.0) * 100.0;
        let step = if unit == "s" { "0.05" } else { "1" };
        view! {
            <div class="curve-range" data-spring=key>
                <span title=ui.t(help)>{ui.t(label)}</span>
                <input type="range" class="range" min=min max=max step=step
                    style=move || format!("--fill: {:.1}%", frac()) prop:value=v.to_string() aria-label=ui.t(label)
                    on:input=move |e| { if let Ok(x) = event_target_value(&e).parse::<f64>() { draft.set(Some(make(t, b, x))) } }
                    on:change=move |e| { if let Ok(x) = event_target_value(&e).parse::<f64>() { commit(make(t, b, x)) } }/>
                <div class="nbox has-units">
                    <input class="nbox-input" inputmode="decimal" prop:value=fmt(v) aria-label=ui.t(label)
                        on:change=move |e| { if let Ok(x) = event_target_value(&e).trim().replace(',', ".").parse::<f64>() { commit(make(t, b, x.clamp(min, max))) } }/>
                    <span class="nbox-suffix">{unit}</span>
                </div>
            </div>
        }
    };
    let c = Curve::Spring(t, b);
    view! {
        <svg class="curve-graph" viewBox="0 0 236 132" role="img" aria-label=ui.t("anim-ease-spring")>
            <path class="curve-guide" d="M8 124 H228 M8 30 H228"/>
            <path class="curve-line" d=move || path(&draft.get().unwrap_or(c), 236.0, 132.0, 8.0, -0.05, 1.3)/>
        </svg>
        {row("anim-spring-time", "anim-spring-time-help", "time", t, 0.1, 3.0, "s", |_, b, x| Curve::Spring(x, b))}
        {row("anim-spring-bounce", "anim-spring-bounce-help", "bounce", b * 100.0, 0.0, 90.0, "%", |t, _, x| Curve::Spring(t, x / 100.0))}
        {on_preview.map(|p| view! {
            <button class="btn btn--small curve-preview" data-action="curve-preview" title=ui.t("anim-preview")
                on:click=move |_| p.run(())>{crate::icons::play()}<span>{ui.t("anim-preview")}</span></button>
        })}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valeurs() {
        assert_eq!(Curve::parse("smooth"), Curve::Preset(0));
        assert_eq!(Curve::parse("spring(0.6,40)"), Curve::Spring(0.6, 0.4));
        assert_eq!(Curve::Spring(0.6, 0.4).value(), "spring(0.6,40)");
        assert_eq!(
            Curve::parse("cubic-bezier(0.2,0,0,1)").value(),
            "cubic-bezier(0.2,0,0,1)"
        );
        // Points d'une courbe prête : son nom.
        assert_eq!(Curve::Bezier([0.65, 0.0, 0.35, 1.0]).value(), "ease");
        assert_eq!(Curve::parse("nimporte"), Curve::Preset(0));
    }

    #[test]
    fn ressort() {
        assert!(spring_at(0.4, 0.0).abs() < 1e-9);
        assert!((spring_at(0.4, 1.0) - 1.0).abs() < 0.02);
        // Avec du rebond, la courbe dépasse 1.
        assert!((0..100).any(|i| spring_at(0.4, f64::from(i) / 100.0) > 1.0));
        assert!((0..100).all(|i| spring_at(0.0, f64::from(i) / 100.0) <= 1.0));
    }
}
