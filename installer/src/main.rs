#![windows_subsystem = "windows"]

mod install;

use std::borrow::Cow;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use serde_json::json;
use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
use tao::window::{Icon, Window, WindowBuilder};
use wry::http::header::CONTENT_TYPE;
use wry::http::{Request, Response};
use wry::{PageLoadEvent, WebContext, WebView, WebViewBuilder};

const INDEX: &[u8] = include_bytes!("../ui/dist/index.html");
const SCRIPT: &[u8] = include_bytes!("../ui/dist/app.js");
const STYLE: &[u8] = include_bytes!("../ui/dist/app.css");

const COMPACT: LogicalSize<f64> = LogicalSize::new(320.0, 330.0);

pub enum Signal {
    Progress(f64, &'static str),
    Done,
    Failed(String),
    Command(String),
    Ready,
}

const AUTO_CLOSE: Duration = Duration::from_secs(10);

struct Session {
    window: Rc<Window>,
    webview: WebView,
    proxy: EventLoopProxy<Signal>,
    demo: bool,
    busy: bool,
    auto: bool,
    page_asked: bool,
    unseen: Option<serde_json::Value>,
}

fn asset(request: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let (body, kind) = match request.uri().path() {
        "/app.js" => (SCRIPT, "text/javascript"),
        "/app.css" => (STYLE, "text/css"),
        "/wallpaper" => return wallpaper(),
        _ => (INDEX, "text/html"),
    };
    Response::builder()
        .header(CONTENT_TYPE, kind)
        .body(Cow::Borrowed(body))
        .unwrap_or_else(|_| Response::new(Cow::Borrowed(&[])))
}

fn wallpaper() -> Response<Cow<'static, [u8]>> {
    let image = std::env::var_os("APPDATA")
        .map(|base| PathBuf::from(base).join("Microsoft/Windows/Themes/TranscodedWallpaper"))
        .and_then(|path| std::fs::read(path).ok())
        .unwrap_or_default();
    Response::new(Cow::Owned(image))
}

fn arrange(window: &Window, compact: bool) {
    let Some(monitor) = window
        .current_monitor()
        .or_else(|| window.primary_monitor())
    else {
        return;
    };
    let area = monitor.size();
    let origin = monitor.position();
    if !compact {
        window.set_outer_position(origin);
        window.set_inner_size(area);
        return;
    }
    let size: PhysicalSize<u32> = COMPACT.to_physical(monitor.scale_factor());
    let margin = (64.0 * monitor.scale_factor()) as i32;
    let x = origin.x + area.width as i32 - size.width as i32 - margin / 3;
    let y = origin.y + area.height as i32 - size.height as i32 - margin;
    window.set_outer_position(PhysicalPosition::new(x, y));
}

struct Backdrop {
    window: Rc<Window>,
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
}

impl Backdrop {
    fn new(window: &Rc<Window>) -> Option<Self> {
        let context = softbuffer::Context::new(window.clone()).ok()?;
        let surface = softbuffer::Surface::new(&context, window.clone()).ok()?;
        Some(Self {
            window: window.clone(),
            surface,
        })
    }

    fn clear(&mut self) -> Option<()> {
        let size = self.window.inner_size();
        let (width, height) = (NonZeroU32::new(size.width)?, NonZeroU32::new(size.height)?);
        self.surface.resize(width, height).ok()?;
        let mut buffer = self.surface.buffer_mut().ok()?;
        buffer.fill(0);
        buffer.present().ok()
    }
}

fn boot_script(auto: bool) -> String {
    let info = json!({
        "version": env!("NOXGLOW_VERSION"),
        "path": install::install_dir().display().to_string(),
        "bytes": env!("NOXGLOW_APP_BYTES").parse::<u64>().unwrap_or(0),
        "installed": install::app_exe().is_file(),
        "auto": auto,
    });
    format!("window.noxSetupInfo = {info};")
}

impl Session {
    fn notify(&self, message: serde_json::Value) {
        let _ = self
            .webview
            .evaluate_script(&format!("window.noxSetup && window.noxSetup({message})"));
    }

    fn request(&mut self, shortcut: bool) {
        self.page_asked = true;
        match self.unseen.take() {
            Some(outcome) => self.notify(outcome),
            None => self.start(shortcut),
        }
    }

    fn finish(&mut self, outcome: serde_json::Value) {
        self.busy = false;
        if self.page_asked {
            self.notify(outcome);
        } else {
            self.unseen = Some(outcome);
        }
    }

    fn close_later(&self) {
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(AUTO_CLOSE);
            let _ = proxy.send_event(Signal::Command("close".into()));
        });
    }

    fn start(&mut self, shortcut: bool) {
        if self.busy {
            return;
        }
        self.busy = true;
        if self.demo {
            install::demo(self.proxy.clone());
        } else {
            install::run(self.proxy.clone(), shortcut);
        }
    }

    fn command(&mut self, name: &str, control_flow: &mut ControlFlow) {
        match name {
            "drag" => {
                let _ = self.window.drag_window();
            }
            "minimize" => self.window.set_minimized(true),
            "close" if !self.busy => *control_flow = ControlFlow::Exit,
            "install" => self.request(true),
            "install-no-shortcut" => self.request(false),
            "launch" => {
                if !self.demo {
                    install::launch();
                }
                *control_flow = ControlFlow::Exit;
            }
            "classic" if !self.busy && (self.demo || install::classic()) => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    }

    fn handle(&mut self, signal: Signal, control_flow: &mut ControlFlow) {
        match signal {
            Signal::Progress(value, stage) => {
                self.notify(json!({ "kind": "progress", "value": value, "stage": stage }));
            }
            Signal::Done => {
                self.finish(json!({ "kind": "done" }));
                if self.auto {
                    self.close_later();
                }
            }
            Signal::Failed(reason) => {
                if self.auto && !self.page_asked {
                    install::launch();
                    self.close_later();
                }
                self.finish(json!({ "kind": "failed", "reason": reason }));
            }
            Signal::Ready => {
                self.window.set_visible(true);
                self.window.set_focus();
            }
            Signal::Command(name) => self.command(&name, control_flow),
        }
    }
}

fn flag(name: &str) -> bool {
    std::env::args()
        .skip(1)
        .any(|arg| arg.eq_ignore_ascii_case(name))
}

fn main() {
    let demo = flag("--demo");
    let passive = flag("/P");
    if flag("/S") && !passive && !demo {
        std::process::exit(if install::silent() { 0 } else { 1 });
    }
    if wry::webview_version().is_err() {
        install::classic();
        return;
    }
    let auto = passive || flag("/UPDATE");
    let event_loop = EventLoopBuilder::<Signal>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title("Noxglow Setup")
        .with_inner_size(COMPACT)
        .with_resizable(false)
        .with_maximizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_undecorated_shadow(false)
        .with_visible(false)
        .with_window_icon(Icon::from_resource(32512, None).ok())
        .build(&event_loop)
        .expect("setup window");
    let window = Rc::new(window);
    arrange(&window, auto);
    let mut backdrop = Backdrop::new(&window);
    if let Some(backdrop) = backdrop.as_mut() {
        backdrop.clear();
    }
    let mut context = WebContext::new(Some(std::env::temp_dir().join("noxglow-setup-webview")));
    let ipc = proxy.clone();
    let loaded = proxy.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_transparent(true)
        .with_custom_protocol("noxsetup".into(), |_, request| asset(request))
        .with_initialization_script(boot_script(auto))
        .with_ipc_handler(move |request| {
            let _ = ipc.send_event(Signal::Command(request.into_body()));
        })
        .with_on_page_load_handler(move |event, _| {
            if matches!(event, PageLoadEvent::Finished) {
                let _ = loaded.send_event(Signal::Ready);
            }
        })
        .with_url("noxsetup://localhost/")
        .build(window.as_ref())
        .expect("setup webview");
    let mut session = Session {
        window,
        webview,
        proxy,
        demo,
        busy: false,
        auto,
        page_asked: false,
        unseen: None,
    };
    if auto {
        session.start(true);
    }
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } if !session.busy => *control_flow = ControlFlow::Exit,
            Event::RedrawRequested(_) => {
                if let Some(backdrop) = backdrop.as_mut() {
                    backdrop.clear();
                }
            }
            Event::UserEvent(signal) => session.handle(signal, control_flow),
            _ => {}
        }
    });
}
