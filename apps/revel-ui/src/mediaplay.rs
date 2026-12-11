//! Vidéos et sons dans Médias (D-222) : miniature tirée du film (image claire prise vers le quart
//! de sa durée, durée affichée), lecture sur place dans la grille, lecteur dans la fiche du média
//! (lecture, barre de lecture, boucle, son, plein écran ; Espace et flèches au clavier).

use crate::{Ui, icons};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

/// Miniature d'une vidéo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Poster {
    /// Image JPEG (adresse `data:`) ; `None` : non lisible ici (codec, canevas refusé).
    pub img: Option<String>,
    /// Moment montré (secondes) quand l'image n'a pas pu être tirée mais la vidéo se lit :
    /// la vidéo elle-même est posée à ce moment.
    pub at: Option<f64>,
    /// Durée (secondes).
    pub duration: Option<f64>,
    pub width: u32,
    pub height: u32,
}

/// Parts du film essayées, dans l'ordre : la première assez claire et contrastée est gardée
/// (les films commencent souvent par un fondu au noir).
const TRIES: [f64; 4] = [0.25, 0.5, 0.1, 0.75];
/// Largeur de la miniature (px).
const WIDTH: u32 = 320;
/// Miniatures tirées en même temps.
const AT_ONCE: usize = 2;

type Waiter = Box<dyn Fn(&Poster)>;

thread_local! {
    static CACHE: RefCell<HashMap<String, Poster>> = RefCell::new(HashMap::new());
    static WAITING: RefCell<HashMap<String, Vec<Waiter>>> = RefCell::new(HashMap::new());
    static QUEUE: RefCell<VecDeque<(String, String)>> = const { RefCell::new(VecDeque::new()) };
    static RUNNING: Cell<usize> = const { Cell::new(0) };
}

/// Durée lisible : `0:09`, `12:04`, `1:02:03`.
pub fn clock(s: f64) -> String {
    if !s.is_finite() || s < 0.0 {
        return "0:00".into();
    }
    let t = s.floor() as u64;
    let (h, m, sec) = (t / 3600, (t / 60) % 60, t % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
}

/// Miniature de la vidéo `src` (clé `key` : adresse, taille et date du fichier), donnée à `done`
/// dès qu'elle est prête (aussitôt si elle l'est déjà).
pub fn poster(src: &str, key: &str, done: impl Fn(&Poster) + 'static) {
    if let Some(p) = CACHE.with(|c| c.borrow().get(key).cloned()) {
        done(&p);
        return;
    }
    let first = WAITING.with(|w| {
        let mut w = w.borrow_mut();
        let list = w.entry(key.to_string()).or_default();
        list.push(Box::new(done));
        list.len() == 1
    });
    if first {
        QUEUE.with(|q| q.borrow_mut().push_back((src.to_string(), key.to_string())));
        pump();
    }
}

fn pump() {
    while RUNNING.with(Cell::get) < AT_ONCE {
        let Some((src, key)) = QUEUE.with(|q| q.borrow_mut().pop_front()) else {
            return;
        };
        RUNNING.with(|r| r.set(r.get() + 1));
        spawn_local(async move {
            let p = make(&src).await;
            // Vidéo illisible (adresse pas encore prête, fichier absent) : redemandée plus tard.
            if p.duration.is_some() || p.width > 0 {
                CACHE.with(|c| c.borrow_mut().insert(key.clone(), p.clone()));
            }
            let list = WAITING
                .with(|w| w.borrow_mut().remove(&key))
                .unwrap_or_default();
            for f in list {
                f(&p);
            }
            RUNNING.with(|r| r.set(r.get() - 1));
            pump();
        });
    }
}

/// Attend l'évènement `ev` de la vidéo (`ms` au plus) ; faux si la vidéo est en erreur.
async fn wait(v: &web_sys::HtmlVideoElement, ev: &str, ms: i32) -> bool {
    let hit = Rc::new(Cell::new(false));
    let failed = Rc::new(Cell::new(false));
    let (h2, f2) = (hit.clone(), failed.clone());
    let cb = Closure::<dyn FnMut()>::new(move || h2.set(true));
    let on_err = Closure::<dyn FnMut()>::new(move || f2.set(true));
    let _ = v.add_event_listener_with_callback(ev, cb.as_ref().unchecked_ref());
    let _ = v.add_event_listener_with_callback("error", on_err.as_ref().unchecked_ref());
    let mut waited = 0;
    while !hit.get() && !failed.get() && waited < ms {
        crate::sleep_ms(40).await;
        waited += 40;
    }
    let _ = v.remove_event_listener_with_callback(ev, cb.as_ref().unchecked_ref());
    let _ = v.remove_event_listener_with_callback("error", on_err.as_ref().unchecked_ref());
    hit.get()
}

fn canvas(
    w: u32,
    h: u32,
) -> Option<(
    web_sys::HtmlCanvasElement,
    web_sys::CanvasRenderingContext2d,
)> {
    let c: web_sys::HtmlCanvasElement =
        document().create_element("canvas").ok()?.dyn_into().ok()?;
    c.set_width(w);
    c.set_height(h);
    let ctx = c.get_context("2d").ok()??.dyn_into().ok()?;
    Some((c, ctx))
}

/// Clarté moyenne et écart (0 à 255) de l'image en cours ; `None` : canevas illisible.
fn light(v: &web_sys::HtmlVideoElement) -> Option<(f64, f64)> {
    let (_, ctx) = canvas(32, 18)?;
    ctx.draw_image_with_html_video_element_and_dw_and_dh(v, 0.0, 0.0, 32.0, 18.0)
        .ok()?;
    let data = ctx.get_image_data(0.0, 0.0, 32.0, 18.0).ok()?.data();
    let lum: Vec<f64> = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| 0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2]))
        .collect();
    let n = lum.len().max(1) as f64;
    let mean = lum.iter().sum::<f64>() / n;
    let dev = (lum.iter().map(|l| (l - mean).powi(2)).sum::<f64>() / n).sqrt();
    Some((mean, dev))
}

async fn make(src: &str) -> Poster {
    let mut out = Poster::default();
    let Some(v) = document()
        .create_element("video")
        .ok()
        .and_then(|e| e.dyn_into::<web_sys::HtmlVideoElement>().ok())
    else {
        return out;
    };
    v.set_cross_origin(Some("anonymous"));
    v.set_muted(true);
    v.set_preload("auto");
    let _ = v.set_attribute("playsinline", "");
    v.set_src(src);
    if !wait(&v, "loadedmetadata", 15_000).await {
        v.set_src("");
        return out;
    }
    let d = v.duration();
    out.duration = d.is_finite().then_some(d);
    out.width = v.video_width();
    out.height = v.video_height();
    if out.width == 0 || out.height == 0 {
        // Son seul, ou image du film illisible ici.
        v.set_src("");
        return out;
    }
    let at = |f: f64| {
        if d.is_finite() && d > 0.0 {
            (d * f).max(0.05)
        } else {
            0.1
        }
    };
    let mut best: Option<(f64, f64)> = None;
    let mut readable = true;
    for f in TRIES {
        let t = at(f);
        v.set_current_time(t);
        if !wait(&v, "seeked", 8_000).await {
            break;
        }
        match light(&v) {
            Some((mean, dev)) => {
                let score = mean + dev;
                if best.is_none_or(|(_, s)| score > s) {
                    best = Some((t, score));
                }
                if mean > 28.0 && dev > 10.0 {
                    break;
                }
            }
            None => {
                readable = false;
                best = Some((t, 0.0));
                break;
            }
        }
    }
    let Some((t, _)) = best else {
        v.set_src("");
        return out;
    };
    if (v.current_time() - t).abs() > 0.01 {
        v.set_current_time(t);
        let _ = wait(&v, "seeked", 8_000).await;
    }
    if readable {
        let h = (f64::from(WIDTH) * f64::from(out.height) / f64::from(out.width)).round() as u32;
        if let Some((c, ctx)) = canvas(WIDTH, h.max(1))
            && ctx
                .draw_image_with_html_video_element_and_dw_and_dh(
                    &v,
                    0.0,
                    0.0,
                    f64::from(WIDTH),
                    f64::from(h),
                )
                .is_ok()
        {
            out.img = c
                .to_data_url_with_type_and_encoder_options("image/jpeg", &0.82.into())
                .ok();
        }
    }
    if out.img.is_none() {
        out.at = Some(t);
    }
    v.set_src("");
    v.load();
    out
}

/// Miniature d'une vidéo dans une grille de médias : image tirée du film, durée ; `play` :
/// bouton de lecture sur place (sans le son), sans ouvrir la fiche.
#[component]
pub fn VideoThumb(src: String, key: String, #[prop(optional)] play: bool) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let p = RwSignal::new(None::<Poster>);
    let key = format!("{src}|{key}");
    poster(&src, &key, move |x| {
        let _ = p.try_set(Some(x.clone()));
    });
    let playing = RwSignal::new(false);
    let progress = RwSignal::new(0.0f64);
    let src = StoredValue::new(src);
    let stop = |e: &leptos::ev::PointerEvent| e.stop_propagation();
    view! {
        <div class="asset-thumb asset-thumb--video" class:is-playing=move || playing.get()>
            {move || match p.get() {
                Some(Poster { img: Some(i), .. }) => view! { <img src=i alt="" draggable="false"/> }.into_any(),
                Some(Poster { at: Some(t), .. }) => view! {
                    <video src=format!("{}#t={t:.2}", src.get_value()) preload="metadata" prop:muted=true playsinline=true></video>
                }.into_any(),
                _ => view! { <span class="asset-icon">{icons::video()}</span> }.into_any(),
            }}
            {move || playing.get().then(|| view! {
                <video class="asset-live" src=src.get_value() autoplay=true prop:muted=true prop:defaultMuted=true loop=true playsinline=true
                    on:timeupdate=move |e| {
                        if let Some(v) = e.target().and_then(|t| t.dyn_into::<web_sys::HtmlMediaElement>().ok()) {
                            let d = v.duration();
                            if d.is_finite() && d > 0.0 {
                                progress.set(v.current_time() / d);
                            }
                        }
                    }></video>
                <span class="asset-progress" style=move || format!("width:{:.1}%", progress.get() * 100.0)></span>
            })}
            {move || p.get().and_then(|x| x.duration).map(|d| view! { <span class="asset-duration">{clock(d)}</span> })}
            {play.then(|| view! {
                <button type="button" class="asset-play" tabindex="-1"
                    title=move || ui.t(if playing.get() { "media-pause-here" } else { "media-play-here" })
                    aria-label=move || ui.t(if playing.get() { "media-pause-here" } else { "media-play-here" })
                    on:pointerdown=move |e| stop(&e) on:pointerup=move |e| stop(&e)
                    on:click=move |e| { e.stop_propagation(); playing.update(|v| *v = !*v); progress.set(0.0); }>
                    {move || if playing.get() { icons::pause() } else { icons::play_solid() }}
                </button>
            })}
        </div>
    }
}

/// Lecteur de la fiche d'un média (vidéo, ou son sans écran) ; `on_meta` : durée et dimensions
/// connues.
#[component]
pub fn MediaPlayer(
    src: Signal<String>,
    video: bool,
    on_meta: Callback<(f64, u32, u32)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let el = NodeRef::<html::Video>::new();
    let screen = NodeRef::<html::Div>::new();
    let paused = RwSignal::new(true);
    let looped = RwSignal::new(true);
    let muted = RwSignal::new(false);
    let now = RwSignal::new(0.0f64);
    let total = RwSignal::new(0.0f64);
    let seeking = RwSignal::new(false);
    let media = move || {
        el.get_untracked()
            .map(|v| -> web_sys::HtmlMediaElement { v.into() })
    };
    let toggle = move || {
        if let Some(m) = media() {
            if m.paused() {
                let _ = m.play();
            } else {
                let _ = m.pause();
            }
        }
    };
    let seek_to = move |t: f64| {
        if let Some(m) = media() {
            let d = total.get_untracked();
            let t = if d > 0.0 { t.clamp(0.0, d) } else { t.max(0.0) };
            m.set_current_time(t);
            now.set(t);
        }
    };
    let at_pointer = move |e: &leptos::ev::PointerEvent| {
        let Some(bar) = e
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let r = bar.get_bounding_client_rect();
        if r.width() > 0.0 {
            let f = ((f64::from(e.client_x()) - r.left()) / r.width()).clamp(0.0, 1.0);
            seek_to(f * total.get_untracked());
        }
    };
    let on_key = move |e: leptos::ev::KeyboardEvent| match e.key().as_str() {
        " " => {
            e.prevent_default();
            toggle();
        }
        "ArrowLeft" => {
            e.prevent_default();
            seek_to(now.get_untracked() - 5.0);
        }
        "ArrowRight" => {
            e.prevent_default();
            seek_to(now.get_untracked() + 5.0);
        }
        _ => {}
    };
    let full = move || {
        if let Some(s) = screen.get_untracked() {
            let _ = s.request_fullscreen();
        }
    };
    let frac = move || {
        let d = total.get();
        if d > 0.0 {
            (now.get() / d).clamp(0.0, 1.0) * 100.0
        } else {
            0.0
        }
    };
    view! {
        <div class="media-player" class:media-player--audio=!video tabindex="0" on:keydown=on_key
            aria-label=ui.t("media-player")>
            <div class="media-screen" node_ref=screen class:is-hidden=!video on:click=move |_| toggle()>
                <video node_ref=el src=move || src.get() preload="metadata" playsinline=true
                    prop:loop=move || looped.get() prop:muted=move || muted.get()
                    on:loadedmetadata=move |_| {
                        if let Some(v) = el.get_untracked() {
                            let d = v.duration();
                            total.set(if d.is_finite() { d } else { 0.0 });
                            on_meta.run((total.get_untracked(), v.video_width(), v.video_height()));
                        }
                    }
                    on:timeupdate=move |_| if !seeking.get_untracked() && let Some(m) = media() { now.set(m.current_time()) }
                    on:play=move |_| paused.set(false)
                    on:pause=move |_| paused.set(true)
                    on:ended=move |_| paused.set(true)></video>
            </div>
            <div class="media-bar">
                <button type="button" class="icon-btn icon-btn--small media-toggle"
                    title=move || ui.t(if paused.get() { "media-play" } else { "media-pause" })
                    aria-label=move || ui.t(if paused.get() { "media-play" } else { "media-pause" })
                    on:click=move |_| toggle()>
                    {move || if paused.get() { icons::play() } else { icons::pause() }}
                </button>
                <span class="media-time">{move || format!("{} / {}", clock(now.get()), clock(total.get()))}</span>
                <div class="media-scrub" role="slider" tabindex="-1"
                    aria-label=ui.t("media-seek") aria-valuemin="0"
                    aria-valuemax=move || format!("{:.0}", total.get())
                    aria-valuenow=move || format!("{:.0}", now.get())
                    title=move || clock(now.get())
                    on:pointerdown=move |e| {
                        if let Some(t) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                            let _ = t.set_pointer_capture(e.pointer_id());
                        }
                        seeking.set(true);
                        at_pointer(&e);
                    }
                    on:pointermove=move |e| if seeking.get_untracked() { at_pointer(&e) }
                    on:pointerup=move |_| seeking.set(false)
                    on:pointercancel=move |_| seeking.set(false)>
                    <i class="media-scrub-fill" style=move || format!("width:{:.2}%", frac())></i>
                    <b class="media-scrub-knob" style=move || format!("left:{:.2}%", frac())></b>
                </div>
                <button type="button" class="icon-btn icon-btn--small" class:is-on=move || looped.get()
                    aria-pressed=move || looped.get().to_string()
                    title=ui.t("media-loop") aria-label=ui.t("media-loop")
                    on:click=move |_| looped.update(|v| *v = !*v)>{icons::repeat_loop()}</button>
                <button type="button" class="icon-btn icon-btn--small"
                    aria-pressed=move || muted.get().to_string()
                    title=move || ui.t(if muted.get() { "media-sound-on" } else { "media-sound-off" })
                    aria-label=move || ui.t(if muted.get() { "media-sound-on" } else { "media-sound-off" })
                    on:click=move |_| muted.update(|v| *v = !*v)>
                    {move || if muted.get() { icons::sound_off() } else { icons::sound() }}
                </button>
                {video.then(|| view! {
                    <button type="button" class="icon-btn icon-btn--small"
                        title=ui.t("media-fullscreen") aria-label=ui.t("media-fullscreen")
                        on:click=move |_| full()>{icons::fullscreen()}</button>
                })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn durees() {
        assert_eq!(clock(9.088), "0:09");
        assert_eq!(clock(724.0), "12:04");
        assert_eq!(clock(3723.5), "1:02:03");
        assert_eq!(clock(f64::NAN), "0:00");
    }
}
