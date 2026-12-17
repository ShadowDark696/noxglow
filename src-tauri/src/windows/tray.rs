use crate::contract::{EdgeMotion, NowPlaying, TraySettings};
use crate::error::Result;
use crate::state::AppState;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use super::tray_icon;

pub const LABEL: &str = "tray";
const TRAY_ID: &str = "noxglow";
const TICK: Duration = Duration::from_millis(33);
const IDLE_TICK: Duration = Duration::from_millis(250);

type Ring = ([f32; 3], [f32; 3]);

pub fn install(app: &AppHandle) -> Result<()> {
    if !is_lazy(app) {
        create_popover(app)?;
    }
    let open = MenuItem::with_id(app, "open", "Open player", true, None::<&str>)?;
    let curtain = MenuItem::with_id(app, "curtain", "Clear desk", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Noxglow", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &curtain, &settings, &quit])?;
    let mark = app_mark(app);
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(mark.clone())
        .tooltip("Noxglow")
        .icon_as_template(false)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => crate::windows::show_desktop(app),
            "curtain" => {
                let handle = app.clone();
                std::thread::spawn(move || {
                    if let Err(error) = crate::windows::curtain::toggle(&handle) {
                        tracing::warn!(%error, "curtain toggle failed");
                    }
                });
            }
            "settings" => crate::windows::open_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::windows::open_tray_popover(tray.app_handle());
            }
        })
        .build(app)?;
    spawn_pulse(app.clone(), mark);
    Ok(())
}

fn is_lazy(app: &AppHandle) -> bool {
    app.state::<Arc<AppState>>()
        .settings()
        .performance
        .lazy_tray
}

pub fn create_popover(app: &AppHandle) -> Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let window = crate::windows::awake(WebviewWindowBuilder::new(
        app,
        LABEL,
        WebviewUrl::App("index.html".into()),
    ))
    .title("Noxglow")
    .inner_size(380.0, 200.0)
    .transparent(true)
    .decorations(false)
    .resizable(false)
    .shadow(false)
    .skip_taskbar(true)
    .always_on_top(true)
    .focused(false)
    .visible(false)
    .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Focused(false)) && is_lazy(&handle) {
            let app = handle.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(250)).await;
                crate::events::on_main(&app, |main| {
                    if !is_popover_focused(main) {
                        if let Some(window) = main.get_webview_window(LABEL) {
                            let _ = window.destroy();
                        }
                    }
                });
            });
        }
    });
    Ok(())
}

struct Look {
    artwork: PathBuf,
    colors: Ring,
    tray: TraySettings,
    icons: Vec<Image<'static>>,
}

struct Shown {
    artwork: PathBuf,
    colors: Ring,
    step: usize,
}

#[derive(Default)]
struct Punch {
    now: f32,
    usual: f32,
}

impl Punch {
    fn read(&mut self, bass: f32, seconds: f32) -> f32 {
        let ease = |time: f32| 1.0 - (-seconds / time).exp();
        let rise = if bass > self.now { 0.004 } else { 0.06 };
        self.now += (bass - self.now) * ease(rise);
        self.usual += (bass - self.usual) * ease(1.2);
        if self.usual > 0.0005 {
            self.now / self.usual
        } else {
            0.0
        }
    }
}

fn beat_step(punch: f32) -> usize {
    (((punch - 1.15) / 0.7).clamp(0.0, 1.0) * 4.0).round() as usize
}

fn tooltip(now: &NowPlaying) -> String {
    let Some(track) = now.track.as_ref() else {
        return "Noxglow".to_string();
    };
    let mut text = format!("Noxglow \u{2014} {}", track.title);
    if !track.artist.is_empty() {
        text.push_str(&format!(" \u{b7} {}", track.artist));
    }
    text.chars().take(127).collect()
}

fn show(app: &AppHandle, icon: Image<'static>) {
    crate::events::on_main(app, move |main| {
        if let Some(tray) = main.tray_by_id(TRAY_ID) {
            let _ = tray.set_icon(Some(icon));
        }
    });
}

fn spawn_pulse(app: AppHandle, mark: Image<'static>) {
    tokio::spawn(async move {
        let mut punch = Punch::default();
        let mut look: Option<Look> = None;
        let mut shown: Option<Shown> = None;
        let mut tip = String::new();
        let mut step = 0;
        let mut stepped_at = Instant::now();
        let mut woke_at = Instant::now();
        loop {
            let playing = app.state::<Arc<AppState>>().is_playing();
            tokio::time::sleep(if playing { TICK } else { IDLE_TICK }).await;
            let elapsed = woke_at.elapsed().as_secs_f32();
            woke_at = Instant::now();
            let state = app.state::<Arc<AppState>>();
            let settings = state.settings();
            let now = state.now_playing();
            let bass = state
                .last_beat
                .lock()
                .map(|value| value.bass)
                .unwrap_or_default();
            let level = punch.read(bass, elapsed);
            let tray = &settings.tray;
            let pulses = settings.edge.motion == EdgeMotion::Music
                && tray.ring
                && tray.ring_pulse
                && now.is_playing;
            let wanted = if pulses { beat_step(level) } else { 0 };
            if wanted != step && stepped_at.elapsed() > Duration::from_millis(100) {
                step = wanted;
                stepped_at = Instant::now();
            }
            let next_tip = tooltip(&now);
            if next_tip != tip {
                tip = next_tip.clone();
                crate::events::on_main(&app, move |main| {
                    if let Some(tray) = main.tray_by_id(TRAY_ID) {
                        let _ = tray.set_tooltip(Some(next_tip));
                    }
                });
            }
            let artwork = now
                .track
                .as_ref()
                .filter(|_| now.is_playing && tray.artwork_icon)
                .and_then(|track| track.artwork_url.as_deref())
                .and_then(crate::art::cache::asset_path);
            let Some(artwork) = artwork else {
                if shown.take().is_some() || look.is_some() {
                    look = None;
                    show(&app, mark.clone());
                }
                continue;
            };
            let palette = state.palette().unwrap_or_default();
            let colors = tray_icon::ring_colors(&settings, &palette);
            let same_look = look.as_ref().is_some_and(|current| {
                current.artwork == artwork && current.colors == colors && current.tray == *tray
            });
            if !same_look {
                let paint_tray = tray.clone();
                let paint_path = artwork.clone();
                let painted = tokio::task::spawn_blocking(move || {
                    let picture = tray_icon::load_artwork(&paint_path)?;
                    Some(
                        tray_icon::BEATS
                            .iter()
                            .map(|&beat| tray_icon::paint(&picture, colors, &paint_tray, beat))
                            .collect::<Vec<_>>(),
                    )
                })
                .await
                .ok()
                .flatten();
                let Some(icons) = painted else {
                    if shown.take().is_some() || look.is_some() {
                        look = None;
                        show(&app, mark.clone());
                    }
                    continue;
                };
                look = Some(Look {
                    artwork: artwork.clone(),
                    colors,
                    tray: tray.clone(),
                    icons,
                });
                shown = None;
            }
            let already_shown = shown.as_ref().is_some_and(|current| {
                current.artwork == artwork && current.colors == colors && current.step == step
            });
            if already_shown {
                continue;
            }
            if let Some(icon) = look.as_ref().and_then(|current| current.icons.get(step)) {
                show(&app, icon.clone());
            }
            shown = Some(Shown {
                artwork: artwork.clone(),
                colors,
                step,
            });
        }
    });
}

fn app_mark(app: &AppHandle) -> Image<'static> {
    app.default_window_icon()
        .map(|icon| Image::new_owned(icon.rgba().to_vec(), icon.width(), icon.height()))
        .unwrap_or_else(|| Image::new_owned(vec![0; 4], 1, 1))
}

pub fn is_popover_focused(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL)
        .and_then(|window| window.is_focused().ok())
        .unwrap_or(false)
}

pub fn local_active(app: &AppHandle) -> bool {
    app.state::<Arc<AppState>>()
        .local_active
        .load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{SourceId, Track};

    fn now_playing(title: &str, artist: &str) -> NowPlaying {
        NowPlaying {
            track: Some(Track {
                id: "x".into(),
                source: SourceId::Local,
                title: title.into(),
                artist: artist.into(),
                album: String::new(),
                artwork_url: None,
                duration_ms: 0,
                explicit: false,
            }),
            ..NowPlaying::default()
        }
    }

    #[test]
    fn beat_steps_stay_between_zero_and_four() {
        assert_eq!(beat_step(0.0), 0);
        assert_eq!(beat_step(1.15), 0);
        assert_eq!(beat_step(1.5), 2);
        assert_eq!(beat_step(4.0), 4);
        assert_eq!(beat_step(100.0), 4);
    }

    #[test]
    fn the_punch_stays_quiet_without_bass_and_responds_to_bass() {
        assert_eq!(Punch::default().read(0.0, 0.033), 0.0);
        assert!(Punch::default().read(0.5, 0.033) > 0.0);
    }

    #[test]
    fn the_tooltip_falls_back_to_the_app_name() {
        assert_eq!(tooltip(&NowPlaying::default()), "Noxglow");
    }

    #[test]
    fn the_tooltip_names_the_track_and_the_artist() {
        assert_eq!(
            tooltip(&now_playing("Song", "Band")),
            "Noxglow \u{2014} Song \u{b7} Band"
        );
        assert_eq!(tooltip(&now_playing("Song", "")), "Noxglow \u{2014} Song");
    }

    #[test]
    fn the_tooltip_never_exceeds_the_system_limit() {
        let long = now_playing(&"a".repeat(300), &"b".repeat(100));
        assert_eq!(tooltip(&long).chars().count(), 127);
    }
}
