use super::capture::common::push_frames;
use super::capture::{tap_limit, RECORD_TAP};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub static ACTIVE: AtomicBool = AtomicBool::new(false);
static RUN: AtomicU64 = AtomicU64::new(0);

const BROWSERS: [&str; 8] = [
    "brave.exe",
    "chrome.exe",
    "msedge.exe",
    "opera.exe",
    "opera_gx.exe",
    "vivaldi.exe",
    "firefox.exe",
    "arc.exe",
];

pub fn start() {
    let run = RUN.fetch_add(1, Ordering::SeqCst) + 1;
    ACTIVE.store(true, Ordering::SeqCst);
    let spawned = std::thread::Builder::new()
        .name("noxglow-record-tap".into())
        .spawn(move || {
            if let Err(error) = capture(run) {
                tracing::warn!(%error, "browser-only recording audio unavailable, using system audio");
            }
            if RUN.load(Ordering::SeqCst) == run {
                ACTIVE.store(false, Ordering::SeqCst);
            }
        });
    if spawned.is_err() {
        ACTIVE.store(false, Ordering::SeqCst);
    }
}

pub fn stop() {
    RUN.fetch_add(1, Ordering::SeqCst);
    ACTIVE.store(false, Ordering::SeqCst);
}

fn capture(run: u64) -> Result<(), String> {
    use wasapi::{initialize_mta, AudioClient, Direction, SampleType, StreamMode, WaveFormat};

    let _ = initialize_mta();
    let pid = browser_audio_pid().ok_or("no browser is playing audio")?;
    let mut client = AudioClient::new_application_loopback_client(pid, true)
        .map_err(|error| error.to_string())?;
    let format = WaveFormat::new(32, 32, SampleType::Float, 48000, 2, None);
    let block_align = format.get_blockalign() as usize;
    let mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: 0,
    };
    client
        .initialize_client(&format, Direction::Capture, mode, None)
        .map_err(|error| error.to_string())?;
    let event = client
        .set_get_eventhandle()
        .map_err(|error| error.to_string())?;
    let reader = client
        .get_audiocaptureclient()
        .map_err(|error| error.to_string())?;
    client.start_stream().map_err(|error| error.to_string())?;
    tracing::info!(pid, "recording audio from the browser only");
    let mut buffer = vec![0u8; block_align * 1024];
    while RUN.load(Ordering::SeqCst) == run {
        if event.wait_for_event(200).is_err() {
            continue;
        }
        while let Ok(Some(frames)) = reader.get_next_packet_size() {
            if frames == 0 {
                break;
            }
            let needed = frames as usize * block_align;
            if buffer.len() < needed {
                buffer.resize(needed, 0);
            }
            let (read, _) = reader
                .read_from_device(&mut buffer[..needed])
                .map_err(|error| error.to_string())?;
            if let Ok(mut tap) = RECORD_TAP.lock() {
                if let Some(samples) = tap.as_mut() {
                    push_frames(
                        samples,
                        &buffer[..read as usize * block_align],
                        block_align,
                        tap_limit(),
                    );
                }
            }
        }
    }
    let _ = client.stop_stream();
    Ok(())
}

fn browser_audio_pid() -> Option<u32> {
    use wasapi::{DeviceEnumerator, Direction, SessionState};

    let device = DeviceEnumerator::new()
        .ok()?
        .get_default_device(Direction::Render)
        .ok()?;
    let sessions = device
        .get_iaudiosessionmanager()
        .ok()?
        .get_audiosessionenumerator()
        .ok()?;
    let mut idle = None;
    for index in 0..sessions.get_count().ok()? {
        let Ok(session) = sessions.get_session(index) else {
            continue;
        };
        let Ok(pid) = session.get_process_id() else {
            continue;
        };
        if pid == 0 || !is_browser(pid) {
            continue;
        }
        if matches!(session.get_state(), Ok(SessionState::Active)) {
            return Some(pid);
        }
        idle.get_or_insert(pid);
    }
    idle
}

fn is_browser(pid: u32) -> bool {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return false;
    };
    let mut path = [0u16; 1024];
    let mut size = path.len() as u32;
    let named = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut size,
        )
    };
    let _ = unsafe { CloseHandle(handle) };
    if named.is_err() {
        return false;
    }
    let full = String::from_utf16_lossy(&path[..size as usize]).to_lowercase();
    let name = full.rsplit('\\').next().unwrap_or_default();
    BROWSERS.contains(&name)
}
