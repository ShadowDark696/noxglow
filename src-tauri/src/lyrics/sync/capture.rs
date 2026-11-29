use crate::error::{AppError, Result};
use crate::state::AppState;
use base64::Engine;
use serde::Deserialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::AppHandle;
use tokio::sync::oneshot;

const STALL: Duration = Duration::from_secs(45);
const LIMIT: Duration = Duration::from_secs(20 * 60);

struct Pending {
    id: String,
    parts: Vec<Option<Vec<u8>>>,
    touched: Instant,
    reply: Option<oneshot::Sender<Result<Vec<i16>>>>,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

#[derive(Debug, Deserialize)]
struct Part {
    id: String,
    #[serde(default)]
    index: Option<usize>,
    #[serde(default)]
    total: Option<usize>,
    #[serde(default)]
    data: Option<String>,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    progress: Option<f64>,
    #[serde(default, rename = "needsListen")]
    needs_listen: bool,
}

pub async fn request(state: &AppState) -> Result<Vec<i16>> {
    let id = uuid::Uuid::new_v4().simple().to_string();
    let (sender, receiver) = oneshot::channel();
    if let Ok(mut slot) = PENDING.lock() {
        *slot = Some(Pending {
            id: id.clone(),
            parts: Vec::new(),
            touched: Instant::now(),
            reply: Some(sender),
        });
    }
    crate::media::browser_bridge::send_action(
        state,
        "capture-audio",
        serde_json::json!({ "id": id }),
    )
    .map_err(|_| AppError::Message("Conecta la extension del navegador".into()))?;
    let outcome = wait(receiver).await;
    if let Ok(mut slot) = PENDING.lock() {
        *slot = None;
    }
    outcome
}

fn idle() -> Duration {
    PENDING
        .lock()
        .ok()
        .and_then(|slot| slot.as_ref().map(|pending| pending.touched.elapsed()))
        .unwrap_or_default()
}

async fn wait(mut receiver: oneshot::Receiver<Result<Vec<i16>>>) -> Result<Vec<i16>> {
    let started = Instant::now();
    loop {
        match tokio::time::timeout(Duration::from_secs(2), &mut receiver).await {
            Ok(Ok(result)) => return result,
            Ok(Err(_)) => return Err(AppError::Message("Se corto la captura de audio".into())),
            Err(_) if idle() > STALL || started.elapsed() > LIMIT => {
                return Err(AppError::Message("El navegador no mando el audio".into()))
            }
            Err(_) => {}
        }
    }
}

pub fn receive(app: &AppHandle, text: &str) {
    let Ok(part) = serde_json::from_str::<Part>(text) else {
        return;
    };
    let Ok(mut slot) = PENDING.lock() else {
        return;
    };
    let Some(pending) = slot.as_mut().filter(|pending| pending.id == part.id) else {
        return;
    };
    pending.touched = Instant::now();
    if part.needs_listen {
        super::report(app, crate::contract::LyricSyncStage::Confirm, 0.0, None);
        return;
    }
    if let Some(progress) = part.progress {
        super::report(app, crate::contract::LyricSyncStage::Listen, progress, None);
        return;
    }
    if let Some(error) = part.error {
        finish(pending, Err(AppError::Message(error)));
        return;
    }
    let (Some(index), Some(total), Some(data)) = (part.index, part.total, part.data) else {
        return;
    };
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) else {
        finish(pending, Err(AppError::Message("Llego audio roto".into())));
        return;
    };
    if pending.parts.len() != total {
        pending.parts = vec![None; total];
    }
    if let Some(cell) = pending.parts.get_mut(index) {
        *cell = Some(bytes);
    }
    if pending.parts.iter().all(Option::is_some) {
        let samples = pending
            .parts
            .iter()
            .flatten()
            .flat_map(|bytes| bytes.as_chunks::<2>().0)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        finish(pending, Ok(samples));
    }
}

pub fn answer(state: &AppState, accept: bool) -> Result<()> {
    let mut slot = PENDING
        .lock()
        .map_err(|_| AppError::Message("Se corto la captura de audio".into()))?;
    let Some(pending) = slot.as_mut() else {
        return Ok(());
    };
    pending.touched = Instant::now();
    if !accept {
        finish(pending, Err(AppError::Message("Cancelada".into())));
        return Ok(());
    }
    let id = pending.id.clone();
    drop(slot);
    crate::media::browser_bridge::send_action(
        state,
        "capture-audio-listen",
        serde_json::json!({ "id": id }),
    )
    .map_err(|_| AppError::Message("Conecta la extension del navegador".into()))
}

fn finish(pending: &mut Pending, result: Result<Vec<i16>>) {
    if let Some(reply) = pending.reply.take() {
        let _ = reply.send(result);
    }
}
