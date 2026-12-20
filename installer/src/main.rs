#![windows_subsystem = "windows"]

mod install;

use std::borrow::Cow;

use serde_json::json;
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::IconExtWindows;
use tao::window::{Icon, Window, WindowBuilder};
use wry::http::header::CONTENT_TYPE;
use wry::http::{Request, Response};
use wry::{WebContext, WebView, WebViewBuilder};

const INDEX: &[u8] = include_bytes!("../ui/dist/index.html");
const SCRIPT: &[u8] = include_bytes!("../ui/dist/app.js");
const STYLE: &[u8] = include_bytes!("../ui/dist/app.css");

const SIZE: LogicalSize<f64> = LogicalSize::new(820.0, 540.0);

pub enum Signal {
    Progress(f64, &'static str),
    Done,
    Failed(String),
    Command(String),
}

struct Session {
    window: Window,
    webview: WebView,
    proxy: EventLoopProxy<Signal>,
    demo: bool,
    busy: bool,
}

fn asset(request: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let (body, kind) = match request.uri().path() {
        "/app.js" => (SCRIPT, "text/javascript"),
        "/app.css" => (STYLE, "text/css"),
        _ => (INDEX, "text/html"),
    };
    Response::builder()
        .header(CONTENT_TYPE, kind)
        .body(Cow::Borrowed(body))
        .unwrap_or_else(|_| Response::new(Cow::Borrowed(&[])))
}

fn center(window: &Window) {
    let Some(monitor) = window.current_monitor() else {
        return;
    };
    let area = monitor.size();
    let origin = monitor.position();
    let outer = window.outer_size();
    let x = origin.x + (area.width.saturating_sub(outer.width) / 2) as i32;
    let y = origin.y + (area.height.saturating_sub(outer.height) / 2) as i32;
    window.set_outer_position(PhysicalPosition::new(x, y));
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
            "install" => self.start(true),
            "install-no-shortcut" => self.start(false),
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
                self.busy = false;
                self.notify(json!({ "kind": "done" }));
            }
            Signal::Failed(reason) => {
                self.busy = false;
                self.notify(json!({ "kind": "failed", "reason": reason }));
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
        .with_inner_size(SIZE)
        .with_min_inner_size(SIZE)
        .with_max_inner_size(SIZE)
        .with_resizable(false)
        .with_maximizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_window_icon(Icon::from_resource(32512, None).ok())
        .build(&event_loop)
        .expect("setup window");
    center(&window);
    let mut context = WebContext::new(Some(std::env::temp_dir().join("noxglow-setup-webview")));
    let ipc = proxy.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_transparent(true)
        .with_custom_protocol("noxsetup".into(), |_, request| asset(request))
        .with_initialization_script(boot_script(auto))
        .with_ipc_handler(move |request| {
            let _ = ipc.send_event(Signal::Command(request.into_body()));
        })
        .with_url("noxsetup://localhost/")
        .build(&window)
        .expect("setup webview");
    let mut session = Session {
        window,
        webview,
        proxy,
        demo,
        busy: false,
    };
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } if !session.busy => *control_flow = ControlFlow::Exit,
            Event::UserEvent(signal) => session.handle(signal, control_flow),
            _ => {}
        }
    });
}
