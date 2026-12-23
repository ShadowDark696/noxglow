pub mod art;
pub mod audio;
mod auto_update;
pub mod commands;
pub mod contract;
#[cfg(windows)]
mod edge_light;
pub mod error;
pub mod events;
pub mod guests;
pub mod hotkeys;
pub mod integrations;
pub mod lyrics;
pub mod media;
pub mod playlists;
pub mod power;
pub mod queue;
pub mod queue_store;
pub mod remote;
pub mod settings;
pub mod sources;
pub mod state;
pub mod stickers;
pub mod storage;
pub mod tv;
pub mod wallpaper;
pub mod windows;

use state::AppState;
use std::sync::Arc;
use tauri::Manager;

#[cfg(test)]
mod contract_guard;
mod logs;
#[cfg(test)]
pub mod mem;
#[cfg(test)]
mod perf_test;
mod report;
mod single;
mod startup;

pub use contract::*;

pub fn run() {
    let started_at = std::time::Instant::now();
    let Ok(runtime) = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    else {
        eprintln!("noxglow could not start the async runtime");
        return;
    };
    let _runtime_guard = runtime.enter();
    let _ = rustls::crypto::ring::default_provider().install_default();
    logs::init();
    report::install();

    let started = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            crate::single::handle(app, &args, std::path::Path::new(&cwd));
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(crate::logs::plugin())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![crate::startup::AUTOSTART_FLAG]),
        ))
        .setup(move |app| {
            let state = Arc::new(AppState::create(app.handle())?);
            app.manage(state);
            crate::events::install(app.handle());
            crate::queue_store::spawn(app.handle().clone());
            crate::windows::bootstrap(app.handle())?;
            crate::windows::rest::spawn(app.handle().clone());
            crate::media::spawn(app.handle().clone());
            crate::audio::spawn(app.handle().clone());
            crate::power::spawn(app.handle().clone());
            crate::storage::spawn(app.handle().clone());
            crate::sources::folders::spawn(app.handle().clone());
            crate::sources::play::spawn_monitor(app.handle().clone());
            crate::integrations::spawn(app.handle().clone());
            crate::remote::resume(app.handle().clone());
            crate::tv::restore(app.handle().clone());
            crate::startup::announce(app.handle());
            crate::wallpaper::proxy::spawn(app.handle().clone());
            crate::wallpaper::spawn_replay(app.handle().clone());
            crate::media::browser_bridge::spawn(app.handle().clone());
            crate::hotkeys::install(app.handle())?;
            crate::single::handle_startup(app.handle());
            crate::auto_update::spawn(app.handle().clone());
            tracing::info!("noxglow backend ready");
            tracing::info!(
                elapsed_ms = started_at.elapsed().as_millis(),
                "startup complete"
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::media::play_pause,
            commands::media::next,
            commands::media::previous,
            commands::media::seek,
            commands::media::set_volume,
            commands::media::set_shuffle,
            commands::media::set_repeat,
            commands::media::like,
            commands::media::liked_tracks,
            commands::media::history_list,
            commands::media::history_clear,
            commands::media::history_stats,
            commands::art::cover_palette,
            commands::audio::analyze_track,
            sources::library::scan_library,
            sources::library::search_library,
            commands::search::search,
            commands::search::play_track,
            commands::search::play_album,
            commands::settings::get_settings,
            commands::settings::set_settings,
            commands::settings::set_source,
            commands::lyrics::lyrics_offset_get,
            commands::lyrics::lyrics_offset_set,
            commands::lyrics::lyrics_search,
            commands::lyrics::lyrics_apply,
            commands::lyrics::lyrics_share,
            commands::lyrics::lyrics_sync,
            commands::lyrics::lyrics_sync_ready,
            commands::lyrics::lyrics_studio_ready,
            commands::lyrics::lyrics_studio_install,
            commands::lyrics::lyrics_sync_listen,
            commands::lyrics::lyrics_translate_ready,
            commands::lyrics::translate_lyrics,
            commands::lyrics::estimate_word_timing,
            commands::playlists::playlists_list,
            commands::playlists::playlist_save,
            commands::playlists::playlist_delete,
            commands::playlists::playlist_import,
            commands::playlists::import_playlist,
            commands::playlists::export_playlist,
            commands::playlists::playlists_web_sync,
            commands::smart::smart_lists,
            commands::smart::smart_list_save,
            commands::smart::smart_list_delete,
            commands::smart::smart_list_tracks,
            commands::queue::queue_reorder,
            commands::queue::queue_remove,
            commands::queue::queue_add,
            commands::local::local_folders,
            commands::local::local_add_folder,
            commands::local::local_remove_folder,
            commands::local::local_pick_folder,
            commands::reveal::reveal_in_folder,
            commands::system::sleep_timer,
            commands::system::monitors,
            commands::system::open_settings,
            commands::system::open_logs,
            commands::system::replay_events,
            commands::system::wallpaper_videos,
            commands::system::wallpaper_add_video,
            commands::system::wallpaper_remove_video,
            commands::system::wallpaper_other_clip,
            commands::system::wallpaper_cache_size,
            commands::system::wallpaper_cache_clear,
            commands::system::storage_usage,
            commands::media::resolve_conflict,
            commands::stickers::stickers_list,
            commands::stickers::sticker_add,
            commands::stickers::sticker_update,
            commands::stickers::sticker_remove,
            commands::stickers::stickers_clear,
            commands::stickers::sticker_url,
            commands::stickers::cut_sticker,
            commands::artist::artist_page,
            commands::extension::extension_state,
            commands::extension::extension_open_folder,
            commands::update::check_update,
            commands::update::install_update,
            commands::update::update_check,
            commands::update::update_install,
            commands::curtain::curtain_toggle,
            commands::recording::record_audio_start,
            commands::recording::record_audio_drain,
            commands::recording::record_audio_stop,
            commands::recording::record_save,
            commands::recording::record_ffmpeg_ready,
            commands::extension::bridge_setup,
            commands::remote::remote_info,
            commands::tv::tv_scan,
            commands::tv::tv_cast,
            commands::tv::tv_stop,
            commands::remote::integrations_ready,
            commands::remote::integration_save,
            commands::remote::integration_forget,
            commands::remote::lastfm_login_start,
            commands::remote::lastfm_login_finish,
            commands::remote::open_web,
            commands::guests::guest_link_start,
            commands::guests::guest_link_stop,
            commands::guests::guest_link_status,
            commands::guests::guest_requests,
            commands::guests::guest_resolve,
        ])
        .build(tauri::generate_context!());
    match started {
        Ok(app) => app.run(|handle, event| match event {
            tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            tauri::RunEvent::Exit => {
                crate::guests::tunnel::shutdown();
                crate::queue_store::flush(handle);
            }
            _ => {}
        }),
        Err(error) => {
            tracing::error!(%error, "noxglow failed to start");
            std::process::exit(1);
        }
    }
}
