use crate::contract::Track;
use crate::error::{AppError, Result};

const SEED_START: u64 = 0x2545_f491_4f6c_dd1d;

#[derive(Debug, Clone)]
pub struct Queue {
    base: Vec<Track>,
    items: Vec<Track>,
    history: Vec<Track>,
    shuffle: bool,
    seed: u64,
}

impl Default for Queue {
    fn default() -> Self {
        Self {
            base: Vec::new(),
            items: Vec::new(),
            history: Vec::new(),
            shuffle: false,
            seed: SEED_START,
        }
    }
}

fn next_seed(seed: u64) -> u64 {
    seed.wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407)
}

fn shuffle_with_seed(items: &mut [Track], seed: u64) {
    let mut state = seed;
    for index in (1..items.len()).rev() {
        state = next_seed(state);
        let pick = (state >> 33) as usize % (index + 1);
        items.swap(index, pick);
    }
}

impl Queue {
    pub fn set_items(&mut self, items: Vec<Track>) {
        self.base = items;
        self.history.clear();
        self.seed = next_seed(self.seed);
        self.rebuild();
    }

    fn rebuild(&mut self) {
        let mut view = self.base.clone();
        if self.shuffle {
            shuffle_with_seed(&mut view, self.seed);
        }
        self.items = view;
    }

    pub fn set_shuffle(&mut self, on: bool) {
        self.shuffle = on;
        self.seed = next_seed(self.seed);
        let remaining: Vec<String> = self.items.iter().map(|track| track.id.clone()).collect();
        let mut view: Vec<Track> = self
            .base
            .iter()
            .filter(|track| remaining.contains(&track.id))
            .cloned()
            .collect();
        if on {
            shuffle_with_seed(&mut view, self.seed);
        }
        self.items = view;
    }

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    pub fn take_next(&mut self) -> Option<Track> {
        if self.items.is_empty() {
            return None;
        }
        let track = self.items.remove(0);
        self.history.push(track.clone());
        Some(track)
    }

    pub fn take_previous(&mut self) -> Option<Track> {
        let track = self.history.pop()?;
        self.items.insert(0, track.clone());
        Some(track)
    }

    pub fn take_last(&mut self) -> Option<Track> {
        let track = self.items.pop()?;
        self.history.push(track.clone());
        Some(track)
    }

    pub fn cycle(&mut self) {
        self.history.clear();
        let mut view = self.base.clone();
        if self.shuffle {
            self.seed = next_seed(self.seed);
            shuffle_with_seed(&mut view, self.seed);
        }
        self.items = view;
    }

    pub fn reorder(&mut self, from: usize, to: usize) -> Result<()> {
        if from >= self.items.len() || to >= self.items.len() || from == to {
            return Err(AppError::InvalidInput("queue index out of range".into()));
        }
        let track = self.items.remove(from);
        self.items.insert(to, track);
        if !self.shuffle {
            self.base = self.items.clone();
        }
        Ok(())
    }

    pub fn remove(&mut self, index: usize) -> Result<()> {
        if index >= self.items.len() {
            return Err(AppError::InvalidInput("queue index out of range".into()));
        }
        let removed = self.items.remove(index);
        self.base.retain(|track| track.id != removed.id);
        Ok(())
    }

    pub fn snapshot(&self) -> Vec<Track> {
        self.items.clone()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::SourceId;

    fn track(id: &str) -> Track {
        Track {
            id: id.into(),
            source: SourceId::Local,
            title: id.into(),
            artist: String::new(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        }
    }

    fn queue(ids: &[&str]) -> Queue {
        let mut queue = Queue::default();
        queue.set_items(ids.iter().map(|id| track(id)).collect());
        queue
    }

    fn ids(items: &[Track]) -> Vec<&str> {
        items.iter().map(|track| track.id.as_str()).collect()
    }

    #[test]
    fn plain_order_is_kept_without_shuffle() {
        let queue = queue(&["a", "b", "c"]);
        assert_eq!(ids(&queue.snapshot()), ["a", "b", "c"]);
    }

    #[test]
    fn shuffle_is_a_permutation() {
        let mut queue = queue(&["a", "b", "c", "d", "e", "f"]);
        queue.set_shuffle(true);
        let snapshot = queue.snapshot();
        let mut seen = ids(&snapshot);
        seen.sort();
        assert_eq!(seen, ["a", "b", "c", "d", "e", "f"]);
    }

    #[test]
    fn shuffle_order_is_stable_until_the_queue_changes() {
        let mut queue = queue(&["a", "b", "c", "d", "e"]);
        queue.set_shuffle(true);
        let first = queue.snapshot();
        let first_ids = ids(&first);
        assert_eq!(ids(&queue.snapshot()), first_ids);
        let taken = queue.take_next().expect("first track");
        assert_eq!(taken.id, first_ids[0]);
        assert_eq!(ids(&queue.snapshot()), first_ids[1..]);
    }

    #[test]
    fn previous_returns_the_track_that_was_playing() {
        let mut queue = queue(&["a", "b", "c"]);
        assert_eq!(queue.take_next().map(|track| track.id), Some("a".into()));
        assert_eq!(queue.take_next().map(|track| track.id), Some("b".into()));
        assert_eq!(
            queue.take_previous().map(|track| track.id),
            Some("b".into())
        );
        assert_eq!(ids(&queue.snapshot()), ["b", "c"]);
    }

    #[test]
    fn previous_on_an_empty_history_is_none() {
        let mut queue = queue(&["a"]);
        assert!(queue.take_previous().is_none());
    }

    #[test]
    fn empty_queue_has_no_next() {
        let mut queue = Queue::default();
        assert!(queue.take_next().is_none());
        assert!(queue.is_empty());
    }

    #[test]
    fn one_track_queue_drains_once() {
        let mut queue = queue(&["only"]);
        assert_eq!(queue.take_next().map(|track| track.id), Some("only".into()));
        assert!(queue.take_next().is_none());
    }

    #[test]
    fn cycle_refills_everything_for_repeat_all() {
        let mut queue = queue(&["a", "b"]);
        queue.take_next();
        queue.take_next();
        assert!(queue.take_next().is_none());
        queue.cycle();
        assert_eq!(queue.len(), 2);
        assert!(queue.take_next().is_some());
    }

    #[test]
    fn take_last_wraps_to_the_end() {
        let mut queue = queue(&["a", "b", "c"]);
        assert_eq!(queue.take_last().map(|track| track.id), Some("c".into()));
        assert_eq!(ids(&queue.snapshot()), ["a", "b"]);
    }

    #[test]
    fn removing_the_current_track_keeps_the_rest() {
        let mut queue = queue(&["a", "b", "c"]);
        queue.remove(0).expect("remove current");
        assert_eq!(ids(&queue.snapshot()), ["b", "c"]);
        assert_eq!(queue.take_next().map(|track| track.id), Some("b".into()));
    }

    #[test]
    fn removing_updates_the_base_for_repeat_all() {
        let mut queue = queue(&["a", "b", "c"]);
        queue.remove(1).expect("remove");
        queue.cycle();
        assert_eq!(ids(&queue.snapshot()), ["a", "c"]);
    }

    #[test]
    fn reorder_moves_a_track() {
        let mut queue = queue(&["a", "b", "c"]);
        queue.reorder(0, 2).expect("reorder");
        assert_eq!(ids(&queue.snapshot()), ["b", "c", "a"]);
        queue.cycle();
        assert_eq!(ids(&queue.snapshot()), ["b", "c", "a"]);
    }

    #[test]
    fn reorder_rejects_bad_indexes() {
        let mut queue = queue(&["a"]);
        assert!(queue.reorder(0, 3).is_err());
        assert!(queue.reorder(1, 0).is_err());
        assert!(queue.reorder(0, 0).is_err());
    }

    #[test]
    fn remove_rejects_out_of_range() {
        let mut queue = queue(&["a"]);
        assert!(queue.remove(2).is_err());
    }

    #[test]
    fn turning_shuffle_off_restores_source_order_of_the_rest() {
        let mut queue = queue(&["a", "b", "c", "d"]);
        queue.set_shuffle(true);
        queue.take_next();
        queue.set_shuffle(false);
        let snapshot = queue.snapshot();
        let mut left = ids(&snapshot);
        left.sort();
        assert_eq!(left.len(), 3);
        assert_eq!(ids(&snapshot)[0], "a");
    }
}
