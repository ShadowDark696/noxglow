use crate::contract::RemoteInfo;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::Deserialize;
use serde_json::json;
use std::net::UdpSocket;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

const PORT: u16 = 47832;

#[derive(Clone)]
struct Remote {
    app: AppHandle,
    token: String,
}

#[derive(Deserialize)]
struct Auth {
    token: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Command {
    pub(crate) action: String,
    value: Option<f64>,
}

static LISTENING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn resume(app: AppHandle) {
    if token_path(&app).exists() {
        open(app);
    }
}

fn listen(port: u16) -> std::io::Result<tokio::net::TcpListener> {
    let listener = std::net::TcpListener::bind(("0.0.0.0", port))?;
    listener.set_nonblocking(true)?;
    tokio::net::TcpListener::from_std(listener)
}

fn open(app: AppHandle) {
    use std::sync::atomic::Ordering;
    if LISTENING.swap(true, Ordering::SeqCst) {
        return;
    }
    let listener = match listen(PORT) {
        Ok(listener) => listener,
        Err(error) => {
            LISTENING.store(false, Ordering::SeqCst);
            tracing::warn!(%error, "remote control port unavailable");
            return;
        }
    };
    let token = read_token(&app);
    tokio::spawn(async move {
        let remote = Remote {
            app: app.clone(),
            token: token.clone(),
        };
        let router = Router::new()
            .route("/", get(page))
            .route("/state", get(state_json))
            .route("/command", post(command))
            .route("/qr.svg", get(qr))
            .layer(axum::extract::DefaultBodyLimit::max(64 * 1024))
            .layer(axum::middleware::map_response(harden))
            .with_state(remote)
            .merge(crate::tv::router(app.clone(), token.clone()));
        tracing::info!(url = %format!("http://{}:{PORT}/", lan_ip()), "remote control ready");
        let _ = axum::serve(listener, router).await;
    });
}

pub(crate) async fn harden(mut response: axum::response::Response) -> axum::response::Response {
    let headers = response.headers_mut();
    headers.insert(
        axum::http::header::X_CONTENT_TYPE_OPTIONS,
        axum::http::HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        axum::http::header::X_FRAME_OPTIONS,
        axum::http::HeaderValue::from_static("SAMEORIGIN"),
    );
    headers.insert(
        axum::http::header::REFERRER_POLICY,
        axum::http::HeaderValue::from_static("no-referrer"),
    );
    response
}

fn authorized(remote: &Remote, auth: &Auth) -> bool {
    auth.token.as_deref() == Some(remote.token.as_str())
}

async fn page(State(remote): State<Remote>, Query(auth): Query<Auth>) -> impl IntoResponse {
    if !authorized(&remote, &auth) {
        return (
            StatusCode::UNAUTHORIZED,
            Html(String::from("<h1>Noxglow</h1>")),
        );
    }
    let token = remote.token.clone();
    let body = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
        <title>Noxglow</title><style>body{{margin:0;background:#08060f;color:#f4f1ff;font-family:system-ui;display:grid;place-items:center;min-height:100vh}}\
        main{{text-align:center}}button{{width:88px;height:88px;margin:10px;border-radius:50%;border:1px solid #3b2c63;background:#171127;color:#f4f1ff;font-size:22px}}\
        h1{{letter-spacing:.2em;font-weight:500;font-size:18px}}#track{{color:#9d92bd;font-size:14px;min-height:20px}}</style></head><body><main>\
        <h1>NOXGLOW</h1><p id=\"track\"></p><div><button onclick=\"send('previous')\">&#9198;</button>\
        <button onclick=\"send('play_pause')\">&#9199;</button><button onclick=\"send('next')\">&#9197;</button></div>\
        <input id=\"volume\" type=\"range\" min=\"0\" max=\"1\" step=\"0.01\" oninput=\"sendValue('volume',this.value)\">\
        <script>const token='{token}';const api=(path,body)=>fetch(path+'?token='+token,body?{{method:'POST',headers:{{'content-type':'application/json'}},body:JSON.stringify(body)}}:undefined);\
        function send(action){{api('/command',{{action}})}}function sendValue(action,value){{api('/command',{{action,value:Number(value)}})}}\
        setInterval(async()=>{{const r=await api('/state');if(!r.ok)return;const s=await r.json();\
        document.getElementById('track').textContent=s.track? s.track.title+' - '+s.track.artist:'Nothing playing';}},1000);</script></main></body></html>"
    );
    (StatusCode::OK, Html(body))
}

async fn state_json(State(remote): State<Remote>, Query(auth): Query<Auth>) -> impl IntoResponse {
    if !authorized(&remote, &auth) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let state = remote
        .app
        .state::<Arc<crate::state::AppState>>()
        .inner()
        .clone();
    Json(state.now_playing()).into_response()
}

async fn command(
    State(remote): State<Remote>,
    Query(auth): Query<Auth>,
    Json(payload): Json<Command>,
) -> impl IntoResponse {
    if !authorized(&remote, &auth) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let result = apply(&remote.app, &payload);
    match result {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "message": error.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Action {
    PlayPause,
    Pause,
    Next,
    Previous,
    Volume(f64),
    Seek(u64),
}

fn finite(action: &str, value: Option<f64>) -> crate::error::Result<f64> {
    match value {
        Some(value) if value.is_finite() => Ok(value),
        Some(_) => Err(AppError::InvalidInput(format!("{action} must be a number"))),
        None => Err(AppError::InvalidInput(format!("{action} needs a value"))),
    }
}

pub(crate) fn parse_action(action: &str, value: Option<f64>) -> crate::error::Result<Action> {
    match action {
        "play_pause" => Ok(Action::PlayPause),
        "pause" => Ok(Action::Pause),
        "next" => Ok(Action::Next),
        "previous" => Ok(Action::Previous),
        "volume" => Ok(Action::Volume(finite(action, value)?.clamp(0.0, 1.0))),
        "seek" => Ok(Action::Seek(finite(action, value)?.max(0.0) as u64)),
        other => Err(AppError::InvalidInput(format!("unknown action: {other}"))),
    }
}

pub(crate) fn apply(app: &AppHandle, payload: &Command) -> crate::error::Result<()> {
    match parse_action(&payload.action, payload.value)? {
        Action::PlayPause => crate::commands::media::toggle_from(app),
        Action::Pause => crate::commands::media::pause_from(app),
        Action::Next => crate::commands::media::next_from(app),
        Action::Previous => crate::commands::media::previous_from(app),
        Action::Volume(volume) => {
            let state = app.state::<Arc<AppState>>().inner().clone();
            let current = state.now_playing();
            crate::commands::media::set_volume_from(app, volume, &current)
        }
        Action::Seek(position_ms) => {
            let state = app.state::<Arc<AppState>>().inner().clone();
            crate::media::current()
                .seek(position_ms)
                .or_else(|_| crate::media::browser_bridge::send_seek(&state, position_ms))
        }
    }
}

async fn qr(State(remote): State<Remote>, Query(auth): Query<Auth>) -> impl IntoResponse {
    if !authorized(&remote, &auth) {
        return (StatusCode::UNAUTHORIZED, String::new()).into_response();
    }
    let url = format!("http://{}:{PORT}/?token={}", lan_ip(), remote.token);
    match qrcode::QrCode::new(url.as_bytes()) {
        Ok(code) => {
            let svg = code
                .render::<qrcode::render::svg::Color>()
                .min_dimensions(240, 240)
                .build();
            (StatusCode::OK, svg).into_response()
        }
        Err(error) => {
            tracing::warn!(%error, "qr generation failed");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

pub fn tv_url(app: &AppHandle) -> String {
    open(app.clone());
    format!("http://{}:{PORT}/tv?token={}", lan_ip(), read_token(app))
}

pub fn info(app: &AppHandle) -> RemoteInfo {
    open(app.clone());
    let url = format!("http://{}:{PORT}/?token={}", lan_ip(), read_token(app));
    let qr = qrcode::QrCode::new(url.as_bytes())
        .ok()
        .map(|code| {
            code.render::<qrcode::render::svg::Color>()
                .min_dimensions(240, 240)
                .build()
        })
        .map(|svg| {
            format!(
                "data:image/svg+xml;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(svg)
            )
        })
        .unwrap_or_default();
    let online = format!("127.0.0.1:{PORT}")
        .parse()
        .map(|address| {
            std::net::TcpStream::connect_timeout(&address, std::time::Duration::from_millis(250))
                .is_ok()
        })
        .unwrap_or(false);
    RemoteInfo { url, qr, online }
}

pub(crate) fn lan_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("8.8.8.8:80")?;
            Ok(socket.local_addr()?.ip().to_string())
        })
        .unwrap_or_else(|_| "127.0.0.1".into())
}

fn token_path(app: &AppHandle) -> PathBuf {
    let base = app
        .path()
        .app_config_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&base);
    base.join("remote-token")
}

fn read_token(app: &AppHandle) -> String {
    let path = token_path(app);
    if let Ok(value) = std::fs::read_to_string(&path) {
        let trimmed = value.trim().to_string();
        if !trimmed.is_empty() {
            return trimmed;
        }
    }
    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let _ = std::fs::write(&path, &token);
    token
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Uri;

    #[tokio::test]
    async fn every_response_carries_the_hardening_headers() {
        let response = harden(axum::response::Response::new(Body::empty())).await;
        let headers = response.headers();
        let value = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
        assert_eq!(value("x-content-type-options"), Some("nosniff"));
        assert_eq!(value("x-frame-options"), Some("SAMEORIGIN"));
        assert_eq!(value("referrer-policy"), Some("no-referrer"));
    }

    #[tokio::test]
    async fn a_taken_port_is_an_error_and_not_a_crash() {
        let first = listen(0).expect("free port");
        let port = first.local_addr().expect("address").port();
        assert!(listen(port).is_err());
    }

    #[test]
    fn the_lan_address_is_at_least_an_address() {
        let address = lan_ip();
        assert!(address.parse::<std::net::IpAddr>().is_ok(), "{address}");
        assert!(!address.is_empty());
    }

    #[test]
    fn the_token_is_read_from_the_query_string() {
        let uri: Uri = "/?token=abc".parse().expect("uri");
        let parsed = Query::<Auth>::try_from_uri(&uri).expect("query");
        assert_eq!(parsed.0.token.as_deref(), Some("abc"));
        let bare: Uri = "/state".parse().expect("uri");
        assert_eq!(
            Query::<Auth>::try_from_uri(&bare).expect("query").0.token,
            None
        );
    }

    #[test]
    fn a_repeated_token_is_a_bad_request() {
        let uri: Uri = "/?token=a&token=b".parse().expect("uri");
        assert!(Query::<Auth>::try_from_uri(&uri).is_err());
    }

    #[test]
    fn the_simple_actions_need_no_value() {
        assert_eq!(parse_action("play_pause", None).unwrap(), Action::PlayPause);
        assert_eq!(parse_action("pause", None).unwrap(), Action::Pause);
        assert_eq!(parse_action("next", None).unwrap(), Action::Next);
        assert_eq!(parse_action("previous", None).unwrap(), Action::Previous);
    }

    #[test]
    fn an_unknown_action_is_refused_by_name() {
        let error = parse_action("format_disk", None).expect_err("unknown");
        assert!(error.to_string().contains("format_disk"));
    }

    #[test]
    fn volume_without_a_value_is_refused() {
        assert!(parse_action("volume", None).is_err());
        assert!(parse_action("seek", None).is_err());
    }

    #[test]
    fn volume_is_kept_between_zero_and_one() {
        assert_eq!(
            parse_action("volume", Some(0.4)).unwrap(),
            Action::Volume(0.4)
        );
        assert_eq!(
            parse_action("volume", Some(4.2)).unwrap(),
            Action::Volume(1.0)
        );
        assert_eq!(
            parse_action("volume", Some(-3.0)).unwrap(),
            Action::Volume(0.0)
        );
    }

    #[test]
    fn a_volume_that_is_not_a_number_is_refused() {
        assert!(parse_action("volume", Some(f64::NAN)).is_err());
        assert!(parse_action("volume", Some(f64::INFINITY)).is_err());
        assert!(parse_action("volume", Some(f64::NEG_INFINITY)).is_err());
    }

    #[test]
    fn seek_never_goes_backwards_past_the_start() {
        assert_eq!(
            parse_action("seek", Some(-5000.0)).unwrap(),
            Action::Seek(0)
        );
        assert_eq!(
            parse_action("seek", Some(1234.9)).unwrap(),
            Action::Seek(1234)
        );
    }

    #[test]
    fn a_seek_that_is_not_a_number_is_refused() {
        assert!(parse_action("seek", Some(f64::NAN)).is_err());
    }

    #[test]
    fn commands_accept_what_the_phone_sends() {
        let call: Command = serde_json::from_str(r#"{"action":"next"}"#).expect("next");
        assert_eq!(call.action, "next");
        assert!(call.value.is_none());
        let loud: Command =
            serde_json::from_str(r#"{"action":"volume","value":0.4}"#).expect("volume");
        assert_eq!(loud.value, Some(0.4));
    }

    #[test]
    fn broken_commands_never_reach_the_player() {
        assert!(serde_json::from_str::<Command>(r#"{"value":0.4}"#).is_err());
        assert!(serde_json::from_str::<Command>(r#"{"action":"volume","value":"loud"}"#).is_err());
        assert!(serde_json::from_str::<Command>("not json").is_err());
    }

    #[tokio::test]
    async fn hardening_keeps_the_answer_headers() {
        let mut response = axum::response::Response::new(Body::empty());
        response.headers_mut().insert(
            axum::http::header::CONTENT_TYPE,
            axum::http::HeaderValue::from_static("text/html"),
        );
        let hardened = harden(response).await;
        assert_eq!(hardened.headers()["content-type"], "text/html");
        assert_eq!(hardened.headers()["x-frame-options"], "SAMEORIGIN");
    }
}
