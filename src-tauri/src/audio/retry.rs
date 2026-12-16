pub(crate) const RESTART_BASE_MS: u64 = 2000;
pub(crate) const RESTART_MAX_MS: u64 = 30000;
pub(crate) const HEALTHY_RUN_MS: u64 = 30000;

pub(crate) fn restart_delay_ms(failures: u32) -> u64 {
    let shift = failures.min(4);
    (RESTART_BASE_MS << shift).min(RESTART_MAX_MS)
}

pub(crate) fn run_was_healthy(uptime_ms: u64) -> bool {
    uptime_ms >= HEALTHY_RUN_MS
}

#[derive(Default)]
pub(crate) struct Backoff {
    failures: u32,
}

impl Backoff {
    pub(crate) fn delay_ms(&mut self, uptime_ms: u64) -> u64 {
        if run_was_healthy(uptime_ms) {
            self.failures = 0;
        }
        let delay = restart_delay_ms(self.failures);
        self.failures = self.failures.saturating_add(1);
        delay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restarts_back_off_until_the_cap() {
        assert_eq!(restart_delay_ms(0), 2000);
        assert_eq!(restart_delay_ms(1), 4000);
        assert_eq!(restart_delay_ms(2), 8000);
        assert_eq!(restart_delay_ms(3), 16000);
        assert_eq!(restart_delay_ms(4), 30000);
        assert_eq!(restart_delay_ms(9), 30000);
        assert_eq!(restart_delay_ms(u32::MAX), 30000);
    }

    #[test]
    fn only_a_long_run_resets_the_backoff() {
        assert!(!run_was_healthy(0));
        assert!(!run_was_healthy(29_999));
        assert!(run_was_healthy(30_000));
        assert!(run_was_healthy(120_000));
    }

    #[test]
    fn backoff_climbs_to_thirty_seconds_and_stays_there() {
        let mut backoff = Backoff::default();
        let delays: Vec<u64> = (0..7).map(|_| backoff.delay_ms(1_000)).collect();
        assert_eq!(delays, vec![2000, 4000, 8000, 16000, 30000, 30000, 30000]);
    }

    #[test]
    fn a_healthy_run_resets_the_backoff() {
        let mut backoff = Backoff::default();
        for _ in 0..5 {
            backoff.delay_ms(1_000);
        }
        assert_eq!(backoff.delay_ms(30_000), 2000);
        assert_eq!(backoff.delay_ms(1_000), 4000);
    }
}
