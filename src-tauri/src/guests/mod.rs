pub mod tunnel;

use crate::contract::{GuestMode, GuestRequest, SourceId, Track};
use crate::events::{self, Event};
use crate::state::AppState;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_SECURITY_POLICY, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
    X_FRAME_OPTIONS,
};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::map_response;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use tokio::task::JoinHandle;

const PAGE: &str = include_str!("page.html");
const CLOSED: &str = "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Noxglow</title></head>\
<body style=\"margin:0;min-height:100vh;display:grid;place-items:center;background:#08060f;color:#f4f1ff;font-family:system-ui;text-align:center\">\
<p>Este link ya no está activo.<br>This link is no longer active.</p></body></html>";
const POLICY: &str = "default-src 'none'; img-src https: data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
const BODY_LIMIT: usize = 2048;
const WINDOW: Duration = Duration::from_secs(120);
const SEARCHES_PER_GUEST: usize = 30;
const SEARCHES_PER_PARTY: usize = 200;
const REQUESTS_PER_PARTY: usize = 60;
const TAPS_PER_GUEST: usize = 15;
const EVERYONE: &str = "*";
const MAX_PENDING: usize = 40;
const MAX_SEEN: usize = 600;
const NAME_LIMIT: usize = 24;
const QUERY_LIMIT: usize = 80;
const RESULTS: usize = 20;
const UPCOMING: usize = 12;
const GUEST_ACTIONS: [&str; 3] = ["play_pause", "next", "previous"];

#[derive(Default)]
struct Party {
    key: Option<String>,
    pending: Vec<GuestRequest>,
    seen: HashMap<String, Track>,
    requests: HashMap<String, Vec<Instant>>,
    searches: HashMap<String, Vec<Instant>>,
    taps: HashMap<String, Vec<Instant>>,
    votes: HashMap<String, HashMap<String, bool>>,
    server: Option<JoinHandle<()>>,
}

static PARTY: LazyLock<Mutex<Party>> = LazyLock::new(|| Mutex::new(Party::default()));

#[derive(Deserialize)]
struct Key {
    key: Option<String>,
}

#[derive(Deserialize)]
struct Lookup {
    key: Option<String>,
    q: Option<String>,
}

#[derive(Deserialize)]
struct Ask {
    id: String,
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Ballot {
    track_id: String,
}

fn party() -> MutexGuard<'static, Party> {
    PARTY
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub async fn serve(app: AppHandle) -> crate::error::Result<u16> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
    let port = listener.local_addr()?.port();
    let router = router(app);
    let task = tokio::spawn(async move {
        if let Err(error) = axum::serve(listener, router).await {
            tracing::warn!(%error, "guest server stopped");
        }
    });
    if let Some(previous) = party().server.replace(task) {
        previous.abort();
    }
    Ok(port)
}

pub fn open_key() -> String {
    let key = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let mut slot = party();
    slot.key = Some(key.clone());
    slot.seen.clear();
    slot.requests.clear();
    slot.searches.clear();
    slot.taps.clear();
    slot.votes.clear();
    key
}

pub fn close() {
    let mut slot = party();
    slot.key = None;
    slot.seen.clear();
    slot.votes.clear();
    if let Some(server) = slot.server.take() {
        server.abort();
    }
}

pub fn pending() -> Vec<GuestRequest> {
    party().pending.clone()
}

pub async fn resolve(
    app: &AppHandle,
    id: &str,
    accept: bool,
) -> crate::error::Result<Vec<GuestRequest>> {
    let (picked, list) = {
        let mut slot = party();
        let picked = slot
            .pending
            .iter()
            .position(|request| request.id == id)
            .map(|index| slot.pending.remove(index));
        (picked, slot.pending.clone())
    };
    events::emit(app, Event::GuestRequests(list.clone()));
    if let (true, Some(request)) = (accept, picked) {
        let state = state_of(app);
        crate::commands::queue::enqueue(app, &state, request.track, false).await?;
    }
    Ok(list)
}

fn router(app: AppHandle) -> Router {
    Router::new()
        .route("/party", get(page))
        .route("/party/state", get(snapshot))
        .route("/party/search", get(search))
        .route("/party/request", post(request))
        .route("/party/vote", post(vote))
        .route("/party/command", post(command))
        .with_state(app)
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(map_response(harden))
}

async fn harden(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn same(expected: &str, given: &str) -> bool {
    expected.len() == given.len()
        && expected
            .bytes()
            .zip(given.bytes())
            .fold(0u8, |difference, (left, right)| difference | (left ^ right))
            == 0
}

fn valid(given: &Option<String>) -> bool {
    let slot = party();
    match (&slot.key, given) {
        (Some(expected), Some(given)) => same(expected, given),
        _ => false,
    }
}

fn client(headers: &HeaderMap) -> String {
    headers
        .get("cf-connecting-ip")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("local")
        .chars()
        .take(64)
        .collect()
}

fn allow(log: &mut HashMap<String, Vec<Instant>>, who: &str, limit: usize) -> bool {
    let now = Instant::now();
    let entries = log.entry(who.to_string()).or_default();
    entries.retain(|at| now.duration_since(*at) < WINDOW);
    if entries.len() >= limit {
        return false;
    }
    entries.push(now);
    true
}

fn allow_both(
    log: &mut HashMap<String, Vec<Instant>>,
    who: &str,
    each: usize,
    total: usize,
) -> bool {
    if !allow(log, EVERYONE, total) {
        return false;
    }
    allow(log, who, each)
}

fn clean_name(name: Option<String>) -> String {
    let cleaned: String = name
        .unwrap_or_default()
        .chars()
        .filter(|letter| !letter.is_control())
        .take(NAME_LIMIT)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "Guest".into()
    } else {
        trimmed.to_string()
    }
}

fn allowed_source(source: SourceId) -> bool {
    !matches!(
        source,
        SourceId::Local | SourceId::Amazon | SourceId::SpotifyWeb
    )
}

fn public_art(track: &Track) -> Option<&str> {
    track
        .artwork_url
        .as_deref()
        .filter(|url| url.starts_with("https://") && allowed_source(track.source))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or_default()
}

fn state_of(app: &AppHandle) -> Arc<AppState> {
    app.state::<Arc<AppState>>().inner().clone()
}

fn shown(track: &Track) -> serde_json::Value {
    json!({
        "title": track.title,
        "artist": track.artist,
        "artworkUrl": public_art(track),
    })
}

fn offered(track: &Track) -> serde_json::Value {
    json!({
        "id": track.id,
        "title": track.title,
        "artist": track.artist,
        "artworkUrl": public_art(track),
    })
}

fn reply(status: StatusCode, reason: &str) -> Response {
    (status, Json(json!({ "ok": false, "reason": reason }))).into_response()
}

async fn page(Query(key): Query<Key>) -> Response {
    if !valid(&key.key) {
        return (StatusCode::NOT_FOUND, Html(CLOSED)).into_response();
    }
    Html(PAGE).into_response()
}

async fn snapshot(State(app): State<AppHandle>, Query(key): Query<Key>) -> Response {
    if !valid(&key.key) {
        return reply(StatusCode::NOT_FOUND, "closed");
    }
    let state = state_of(&app);
    let playing = state.now_playing();
    let upcoming: Vec<serde_json::Value> = crate::commands::queue::lock(&state)
        .map(|slot| slot.snapshot())
        .unwrap_or_default()
        .iter()
        .take(UPCOMING)
        .map(shown)
        .collect();
    let guests = state.settings().guests;
    Json(json!({
        "mode": guests.mode,
        "playing": playing.track.as_ref().map(shown),
        "isPlaying": playing.is_playing,
        "upcoming": upcoming,
    }))
    .into_response()
}

async fn search(
    State(app): State<AppHandle>,
    headers: HeaderMap,
    Query(lookup): Query<Lookup>,
) -> Response {
    if !valid(&lookup.key) {
        return reply(StatusCode::NOT_FOUND, "closed");
    }
    let who = client(&headers);
    let permitted = allow_both(
        &mut party().searches,
        &who,
        SEARCHES_PER_GUEST,
        SEARCHES_PER_PARTY,
    );
    if !permitted {
        return reply(StatusCode::TOO_MANY_REQUESTS, "limit");
    }
    let query: String = lookup
        .q
        .unwrap_or_default()
        .chars()
        .filter(|letter| !letter.is_control())
        .take(QUERY_LIMIT)
        .collect();
    let state = state_of(&app);
    let source = state.settings().source;
    let found = match crate::sources::search(&state, &query, source).await {
        Ok(found) => found,
        Err(_) => crate::sources::search(&state, &query, SourceId::Auto)
            .await
            .unwrap_or_default(),
    };
    let tracks: Vec<Track> = found
        .top
        .into_iter()
        .filter(|track| allowed_source(track.source))
        .take(RESULTS)
        .collect();
    {
        let mut slot = party();
        if slot.seen.len() > MAX_SEEN {
            slot.seen.clear();
        }
        for track in &tracks {
            slot.seen.insert(track.id.clone(), track.clone());
        }
    }
    Json(json!({ "tracks": tracks.iter().map(offered).collect::<Vec<_>>() })).into_response()
}

async fn request(
    State(app): State<AppHandle>,
    headers: HeaderMap,
    Query(key): Query<Key>,
    Json(ask): Json<Ask>,
) -> Response {
    if !valid(&key.key) {
        return reply(StatusCode::NOT_FOUND, "closed");
    }
    let state = state_of(&app);
    let guests = state.settings().guests;
    let found = party().seen.get(&ask.id).cloned();
    let Some(track) = found else {
        return reply(StatusCode::BAD_REQUEST, "unknown");
    };
    let each = usize::from(guests.per_guest_limit.clamp(1, 20));
    let permitted = allow_both(
        &mut party().requests,
        &client(&headers),
        each,
        REQUESTS_PER_PARTY,
    );
    if !permitted {
        return reply(StatusCode::TOO_MANY_REQUESTS, "limit");
    }
    let from = clean_name(ask.name);
    if guests.mode == GuestMode::Approve {
        let list = {
            let mut slot = party();
            if slot.pending.len() >= MAX_PENDING {
                return reply(StatusCode::TOO_MANY_REQUESTS, "full");
            }
            slot.pending.push(GuestRequest {
                id: uuid::Uuid::new_v4().simple().to_string(),
                track,
                from,
                at: now_ms(),
            });
            slot.pending.clone()
        };
        events::emit(&app, Event::GuestRequests(list));
        return Json(json!({ "ok": true, "status": "pending" })).into_response();
    }
    tracing::info!(title = %track.title, from = %from, "guest added a song");
    match crate::commands::queue::enqueue(&app, &state, track, false).await {
        Ok(_) => Json(json!({ "ok": true, "status": "queued" })).into_response(),
        Err(error) => {
            tracing::warn!(%error, "guest song could not be queued");
            reply(StatusCode::BAD_GATEWAY, "failed")
        }
    }
}

async fn vote(
    State(app): State<AppHandle>,
    headers: HeaderMap,
    Query(key): Query<Key>,
    Json(ballot): Json<Ballot>,
) -> Response {
    if !valid(&key.key) {
        return reply(StatusCode::NOT_FOUND, "closed");
    }
    let track_id = ballot.track_id.trim();
    if track_id.is_empty() {
        return reply(StatusCode::BAD_REQUEST, "unknown");
    }
    let counted = {
        let mut slot = party();
        if slot.votes.len() > MAX_SEEN {
            slot.votes.clear();
        }
        count_vote(&mut slot.votes, &client(&headers), track_id)
    };
    if !counted {
        return Json(json!({ "ok": true, "counted": false })).into_response();
    }
    let order = ranking(&party().votes);
    let state = state_of(&app);
    let Ok(mut queue) = crate::commands::queue::lock(&state) else {
        return reply(StatusCode::INTERNAL_SERVER_ERROR, "failed");
    };
    queue.promote(&order);
    let items = queue.snapshot();
    drop(queue);
    events::emit(&app, Event::PartyQueue(items));
    Json(json!({ "ok": true, "counted": true })).into_response()
}

fn count_vote(
    votes: &mut HashMap<String, HashMap<String, bool>>,
    who: &str,
    track_id: &str,
) -> bool {
    let ballots = votes.entry(who.to_string()).or_default();
    if ballots.contains_key(track_id) {
        return false;
    }
    ballots.insert(track_id.to_string(), true);
    true
}

fn ranking(votes: &HashMap<String, HashMap<String, bool>>) -> Vec<String> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for ballots in votes.values() {
        for track_id in ballots.keys() {
            *counts.entry(track_id.as_str()).or_default() += 1;
        }
    }
    let mut ranked: Vec<(&str, usize)> = counts.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));
    ranked
        .into_iter()
        .map(|(track_id, _)| track_id.to_string())
        .collect()
}

async fn command(
    State(app): State<AppHandle>,
    headers: HeaderMap,
    Query(key): Query<Key>,
    Json(payload): Json<crate::remote::Command>,
) -> Response {
    if !valid(&key.key) {
        return reply(StatusCode::NOT_FOUND, "closed");
    }
    if state_of(&app).settings().guests.mode != GuestMode::Control
        || !GUEST_ACTIONS.contains(&payload.action.as_str())
    {
        return reply(StatusCode::FORBIDDEN, "mode");
    }
    let permitted = allow(&mut party().taps, &client(&headers), TAPS_PER_GUEST);
    if !permitted {
        return reply(StatusCode::TOO_MANY_REQUESTS, "limit");
    }
    match crate::remote::apply(&app, &payload) {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(error) => {
            tracing::warn!(%error, "guest command failed");
            reply(StatusCode::BAD_REQUEST, "failed")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_client_votes_once_per_song() {
        let mut votes = HashMap::new();
        assert!(count_vote(&mut votes, "a", "x"));
        assert!(!count_vote(&mut votes, "a", "x"));
        assert!(count_vote(&mut votes, "b", "x"));
    }

    #[test]
    fn more_votes_go_first_and_ties_stay_stable() {
        let mut votes = HashMap::new();
        count_vote(&mut votes, "a", "z");
        count_vote(&mut votes, "b", "z");
        count_vote(&mut votes, "a", "y");
        count_vote(&mut votes, "b", "w");
        assert_eq!(ranking(&votes), vec!["z", "w", "y"]);
    }

    fn track(source: SourceId, art: Option<&str>) -> Track {
        Track {
            id: "C:/Users/someone/Music/song.mp3".into(),
            source,
            title: "Song".into(),
            artist: "Artist".into(),
            album: String::new(),
            artwork_url: art.map(String::from),
            duration_ms: 0,
            explicit: false,
        }
    }

    #[test]
    fn names_are_trimmed_and_capped() {
        assert_eq!(clean_name(Some("  Ana  ".into())), "Ana");
        assert_eq!(clean_name(Some("x".repeat(60))).chars().count(), NAME_LIMIT);
        assert_eq!(clean_name(None), "Guest");
        assert_eq!(clean_name(Some("\u{7}\n".into())), "Guest");
    }

    #[test]
    fn each_guest_gets_their_own_budget() {
        let mut log = HashMap::new();
        assert!(allow(&mut log, "a", 2));
        assert!(allow(&mut log, "a", 2));
        assert!(!allow(&mut log, "a", 2));
        assert!(allow(&mut log, "b", 2));
    }

    #[test]
    fn the_whole_party_shares_a_ceiling() {
        let mut log = HashMap::new();
        assert!(allow_both(&mut log, "a", 5, 2));
        assert!(allow_both(&mut log, "b", 5, 2));
        assert!(!allow_both(&mut log, "c", 5, 2));
    }

    #[test]
    fn local_files_are_never_offered_or_revealed() {
        assert!(!allowed_source(SourceId::Local));
        assert!(allowed_source(SourceId::Ytmusic));
        let local = track(SourceId::Local, Some("https://cdn.example/a.jpg"));
        let shown = shown(&local);
        assert!(shown.get("id").is_none());
        assert!(shown["artworkUrl"].is_null());
        assert!(!shown.to_string().contains("Users"));
    }

    #[test]
    fn only_https_artwork_leaves_the_machine() {
        let asset = track(SourceId::Ytmusic, Some("asset://localhost/C:/cover.jpg"));
        assert!(shown(&asset)["artworkUrl"].is_null());
        let web = track(SourceId::Ytmusic, Some("https://i.ytimg.com/a.jpg"));
        assert_eq!(shown(&web)["artworkUrl"], "https://i.ytimg.com/a.jpg");
    }

    #[test]
    fn keys_must_match_exactly() {
        assert!(same("abc", "abc"));
        assert!(!same("abc", "abd"));
        assert!(!same("abc", "ab"));
    }
}
