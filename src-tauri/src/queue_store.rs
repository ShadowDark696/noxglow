use crate::commands::queue::lock;
use crate::contract::Track;
use crate::error::Result;
use crate::events::{self, Event};
use crate::state::AppState;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

const FILE: &str = "queue.json";
const EVERY: Duration = Duration::from_secs(3);

fn path(state: &AppState) -> PathBuf {
    state.config_dir.join(FILE)
}

fn load(state: &AppState) -> Vec<Track> {
    std::fs::read(path(state))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save(state: &AppState, tracks: &[Track]) -> Result<()> {
    let target = path(state);
    let partial = target.with_extension("json.part");
    std::fs::write(&partial, serde_json::to_vec(tracks)?)?;
    std::fs::rename(&partial, &target)?;
    Ok(())
}

fn added(state: &AppState) -> Option<Vec<Track>> {
    lock(state).ok().map(|slot| slot.pinned_in_order())
}

pub fn spawn(app: AppHandle) {
    let state = app.state::<Arc<AppState>>().inner().clone();
    let saved = load(&state);
    if !saved.is_empty() {
        let restored = lock(&state).ok().map(|mut slot| {
            slot.restore_pinned(saved.clone());
            slot.snapshot()
        });
        if let Some(items) = restored {
            events::emit(&app, Event::UpNext(items));
        }
        tracing::info!(count = saved.len(), "queue restored");
    }
    tokio::spawn(async move {
        let mut last = saved;
        loop {
            tokio::time::sleep(EVERY).await;
            let Some(current) = added(&state) else {
                continue;
            };
            if current == last {
                continue;
            }
            match save(&state, &current) {
                Ok(()) => last = current,
                Err(error) => tracing::warn!(%error, "queue could not be saved"),
            }
        }
    });
}

pub fn flush(app: &AppHandle) {
    let Some(state) = app.try_state::<Arc<AppState>>() else {
        return;
    };
    if let Some(current) = added(&state) {
        if let Err(error) = save(&state, &current) {
            tracing::warn!(%error, "queue could not be saved on exit");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::contract::{SourceId, Track};
    use crate::queue::Queue;

    fn track(id: &str) -> Track {
        Track {
            id: id.into(),
            source: SourceId::Ytmusic,
            title: id.into(),
            artist: String::new(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        }
    }

    fn ids(items: &[Track]) -> Vec<&str> {
        items.iter().map(|track| track.id.as_str()).collect()
    }

    #[test]
    fn only_songs_you_added_are_kept() {
        let mut queue = Queue::default();
        queue.set_items(vec![track("suggested")]);
        queue.add(track("mine"), false);
        queue.add(track("first"), true);
        assert_eq!(ids(&queue.pinned_in_order()), ["first", "mine"]);
    }

    #[test]
    fn restored_songs_come_back_in_order_before_suggestions() {
        let mut queue = Queue::default();
        queue.restore_pinned(vec![track("a"), track("b")]);
        queue.set_items(vec![track("suggested"), track("b")]);
        assert_eq!(ids(&queue.snapshot()), ["a", "b", "suggested"]);
        assert_eq!(ids(&queue.pinned_in_order()), ["a", "b"]);
    }

    #[test]
    fn reordering_is_what_gets_saved() {
        let mut queue = Queue::default();
        queue.restore_pinned(vec![track("a"), track("b")]);
        queue.reorder(0, 1).expect("reorder");
        assert_eq!(ids(&queue.pinned_in_order()), ["b", "a"]);
    }
}
