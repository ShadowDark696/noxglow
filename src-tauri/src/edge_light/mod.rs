mod alarm;
mod colors;
mod gpu;
mod motion;
mod shaders;
mod stage;
mod window;

use crate::contract::{EdgeSettings, EdgeStyle, PowerState};
use crate::state::AppState;
use alarm::Alarm;
use stage::{Paint, Screen, Stage};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::HWND;

const RETRY: Duration = Duration::from_secs(2);
const LET_GO_AFTER: Duration = Duration::from_secs(30);
const MAX_FAILURES: u32 = 4;

#[derive(Default)]
struct Scene {
    paint: Option<Paint>,
    screens: Vec<Screen>,
    power: PowerState,
    is_fresh: bool,
}

struct Desk {
    scene: Mutex<Scene>,
    alarm: Alarm,
}

static DESK: OnceLock<Option<Desk>> = OnceLock::new();
static HAS_FAILED: AtomicBool = AtomicBool::new(false);

impl Desk {
    fn scene(&self) -> MutexGuard<'_, Scene> {
        self.scene.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, app: &AppHandle, screens: Option<Vec<Screen>>) {
        let state = app.state::<Arc<AppState>>();
        let settings = state.settings();
        let palette = state.palette();
        let is_playing = state.is_playing();
        let mut scene = self.scene();
        let mut screens = screens.unwrap_or_else(|| scene.screens.clone());
        for screen in &mut screens {
            screen.is_lit = is_lit(&settings.edge, &screen.id, &scene.power);
        }
        let paint = Some(Paint::new(
            &settings.edge,
            &settings.performance,
            &scene.power,
            palette.as_ref(),
            is_playing,
        ));
        if scene.paint == paint && scene.screens == screens {
            return;
        }
        scene.paint = paint;
        scene.screens = screens;
        scene.is_fresh = true;
        drop(scene);
        self.alarm.ring();
    }
}

fn is_lit(edge: &EdgeSettings, id: &str, power: &PowerState) -> bool {
    edge.enabled
        && edge.per_monitor.get(id).copied().unwrap_or(true)
        && (!edge.only_on_desktop || power.desktop_front)
}

fn desk(app: &AppHandle) -> Option<&'static Desk> {
    DESK.get_or_init(|| {
        let alarm = match Alarm::new() {
            Ok(alarm) => alarm,
            Err(error) => {
                tracing::warn!(%error, "edge light has no timer");
                HAS_FAILED.store(true, Ordering::Relaxed);
                return None;
            }
        };
        let app = app.clone();
        let started = std::thread::Builder::new()
            .name("edge-light".into())
            .spawn(move || run(&app));
        if let Err(error) = started {
            tracing::warn!(%error, "edge light thread could not start");
            HAS_FAILED.store(true, Ordering::Relaxed);
            return None;
        }
        Some(Desk {
            scene: Mutex::new(Scene::default()),
            alarm,
        })
    })
    .as_ref()
}

pub fn can_draw(style: EdgeStyle) -> bool {
    style != EdgeStyle::Ticker && !HAS_FAILED.load(Ordering::Relaxed)
}

pub fn sync(app: &AppHandle, owner: Option<HWND>) {
    let Some(desk) = desk(app) else {
        return;
    };
    let edge = app.state::<Arc<AppState>>().settings().edge;
    let mut old = desk.scene().screens.clone();
    let mut screens = Vec::new();
    for (index, monitor) in app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let id = crate::windows::monitors::key(index, monitor);
        let position = monitor.position();
        let size = monitor.size();
        let known = old.iter().position(|screen| screen.id == id);
        let known = known.map(|index| old.swap_remove(index).window);
        let is_wanted = edge.enabled && edge.per_monitor.get(&id).copied().unwrap_or(true);
        let handle = match known.filter(|handle| window::is_alive(*handle)) {
            Some(handle) => handle,
            None if !is_wanted => continue,
            None => match window::create(position.x, position.y, size.width, size.height, owner) {
                Ok(handle) => handle,
                Err(error) => {
                    tracing::warn!(%error, "edge window could not be created");
                    continue;
                }
            },
        };
        window::follow(handle, owner);
        screens.push(Screen {
            id,
            window: handle,
            width: size.width,
            height: size.height,
            scale: monitor.scale_factor().max(0.5),
            is_lit: false,
        });
    }
    desk.change(app, Some(screens));
    for screen in old {
        window::destroy(screen.window);
    }
}

pub fn refresh(app: &AppHandle) {
    if let Some(Some(desk)) = DESK.get() {
        desk.change(app, None);
    }
}

pub fn note_power(app: &AppHandle, power: PowerState) {
    if let Some(desk) = desk(app) {
        desk.scene().power = power;
        desk.change(app, None);
    }
}

pub fn close() {
    let Some(Some(desk)) = DESK.get() else {
        return;
    };
    let old = std::mem::take(&mut desk.scene().screens);
    if old.is_empty() {
        return;
    }
    desk.scene().is_fresh = true;
    desk.alarm.ring();
    for screen in old {
        window::destroy(screen.window);
    }
}

fn run(app: &AppHandle) {
    let Some(desk) = DESK.wait() else {
        return;
    };
    let state = app.state::<Arc<AppState>>().inner().clone();
    let started = Instant::now();
    let mut stage = None;
    let mut failures = 0;
    loop {
        let (paint, screens, is_fresh) = {
            let mut scene = desk.scene();
            let is_fresh = std::mem::take(&mut scene.is_fresh);
            (scene.paint, scene.screens.clone(), is_fresh)
        };
        let Some(paint) = paint.filter(|_| !screens.is_empty()) else {
            stage = None;
            desk.alarm.wait(None);
            continue;
        };
        let is_dark = paint.is_hidden || !screens.iter().any(|screen| screen.is_lit);
        if is_dark && stage.is_none() {
            desk.alarm.wait(None);
            continue;
        }
        let beat = state.last_beat.lock().map(|beat| *beat).unwrap_or_default();
        let now = started.elapsed().as_secs_f64();
        match draw(&mut stage, |stage| {
            stage.draw(&paint, &screens, &beat, now, is_fresh)
        }) {
            Ok(Some(seconds)) => {
                failures = 0;
                desk.alarm.wait(Some(Duration::from_secs_f64(seconds)));
            }
            Ok(None) => {
                failures = 0;
                let is_left = !desk.alarm.wait(is_dark.then_some(LET_GO_AFTER));
                if is_dark && is_left {
                    stage = None;
                }
            }
            Err(error) => {
                stage = None;
                failures += 1;
                tracing::warn!(%error, failures, "edge light could not be drawn");
                if failures >= MAX_FAILURES {
                    give_up(app);
                    return;
                }
                desk.alarm.wait(Some(RETRY));
            }
        }
    }
}

fn draw<T>(
    stage: &mut Option<Stage>,
    task: impl FnOnce(&mut Stage) -> windows::core::Result<T>,
) -> windows::core::Result<T> {
    match stage {
        Some(stage) => task(stage),
        None => task(stage.insert(Stage::new()?)),
    }
}

fn give_up(app: &AppHandle) {
    HAS_FAILED.store(true, Ordering::Relaxed);
    crate::events::on_main(app, |main| {
        if let Err(error) = crate::windows::edge::sync(main) {
            tracing::warn!(%error, "edge pages could not take over");
        }
    });
}
