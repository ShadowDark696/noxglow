use std::time::Duration;
use windows::core::Result;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CreateEventW, CreateWaitableTimerExW, SetEvent, SetWaitableTimer, WaitForMultipleObjects,
    WaitForSingleObject, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE, TIMER_ALL_ACCESS,
};

pub struct Alarm {
    bell: HANDLE,
    timer: HANDLE,
}

unsafe impl Send for Alarm {}
unsafe impl Sync for Alarm {}

impl Alarm {
    pub fn new() -> Result<Self> {
        unsafe {
            let bell = CreateEventW(None, false, false, None)?;
            let precise = CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS.0,
            );
            let timer = match precise {
                Ok(timer) => timer,
                Err(_) => CreateWaitableTimerExW(None, None, 0, TIMER_ALL_ACCESS.0)?,
            };
            Ok(Self { bell, timer })
        }
    }

    pub fn ring(&self) {
        if let Err(error) = unsafe { SetEvent(self.bell) } {
            tracing::warn!(%error, "edge light could not be woken");
        }
    }

    pub fn wait(&self, longest: Option<Duration>) -> bool {
        let rang = unsafe {
            match longest {
                None => WaitForSingleObject(self.bell, INFINITE),
                Some(longest) => {
                    let due = -(longest.as_nanos().div_ceil(100).max(1) as i64);
                    if SetWaitableTimer(self.timer, &due, 0, None, None, false).is_err() {
                        WaitForSingleObject(self.bell, longest.as_millis().max(1) as u32)
                    } else {
                        WaitForMultipleObjects(&[self.bell, self.timer], false, INFINITE)
                    }
                }
            }
        };
        rang == WAIT_OBJECT_0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn a_bell_ends_the_wait_early() {
        let alarm = Alarm::new().expect("alarm");
        alarm.ring();
        assert!(alarm.wait(None));
        alarm.ring();
        assert!(alarm.wait(Some(Duration::from_secs(60))));
    }

    #[test]
    fn silence_lasts_as_long_as_asked() {
        let alarm = Alarm::new().expect("alarm");
        let began = Instant::now();
        assert!(!alarm.wait(Some(Duration::from_millis(30))));
        assert!(began.elapsed() >= Duration::from_millis(29));
    }
}
