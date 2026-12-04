use std::sync::Mutex;

static RAISED: Mutex<String> = Mutex::new(String::new());
static KEPT: Mutex<String> = Mutex::new(String::new());

pub fn should_raise(there: &str) -> bool {
    let kept = KEPT.lock().map(|value| value.clone()).unwrap_or_default();
    if kept == there {
        return false;
    }
    let Ok(mut raised) = RAISED.lock() else {
        return false;
    };
    if *raised == there {
        return false;
    }
    *raised = there.to_string();
    true
}

pub fn keep_both() {
    let raised = RAISED.lock().map(|value| value.clone()).unwrap_or_default();
    if let Ok(mut kept) = KEPT.lock() {
        *kept = raised;
    }
}

pub fn clear() {
    if let Ok(mut raised) = RAISED.lock() {
        raised.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static SERIAL: Mutex<()> = Mutex::new(());

    fn reset() -> std::sync::MutexGuard<'static, ()> {
        let guard = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
        clear();
        if let Ok(mut kept) = KEPT.lock() {
            kept.clear();
        }
        guard
    }

    #[test]
    fn same_conflict_is_raised_once() {
        let _guard = reset();
        assert!(should_raise("spotify"));
        assert!(!should_raise("spotify"));
    }

    #[test]
    fn kept_source_never_raises_again() {
        let _guard = reset();
        assert!(should_raise("apple"));
        keep_both();
        clear();
        assert!(!should_raise("apple"));
    }
}
