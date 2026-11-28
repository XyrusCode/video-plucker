mod bookmarks;
mod commands;
mod dump;
mod engine;
mod errors;
mod history;
mod ledger;
mod extractors;
mod platform;
mod pluck;
mod retry;
mod search_commands;
mod sidecar;
mod tray;

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use url::Url;

pub struct PluckJob {
    pub pid: u32,
    pub cancelled: Arc<AtomicBool>,
    pub paused: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct PluckState(pub Mutex<HashMap<u64, PluckJob>>);


fn show_main_window(app: &AppHandle) {
    ensure_main_window(app);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Creates the main window if it does not exist.
///
/// The window declared in `tauri.conf.json` is only built at boot. Once it has
/// been destroyed by the tray teardown ([`hide_to_tray`]) it is rebuilt here
/// with the same geometry, and the frontend reattaches to the jobs that kept
/// running in the backend.
fn ensure_main_window(app: &AppHandle) {
    if app.get_webview_window("main").is_some() {
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Video Plucker")
        .inner_size(920.0, 680.0)
        .min_inner_size(700.0, 500.0)
        .build();
}

/// Hides the window to the tray and, if it is still hidden after a short
/// grace period, destroys it. The webview is the app's heaviest idle cost —
/// a hidden window kept compositing forever — so teardown is the point: the
/// backend keeps every download running, and the window is rebuilt on demand
/// (tray click, deep link). The grace period keeps a quick un-hide cheap, and
/// doubles as the window in which the frontend flushes its stores after the
/// `pluck://ui-hiding` event.
fn hide_to_tray(window: &tauri::Window) {
    let _ = window.hide();
    // The frontend flushes its stores while the webview is still alive.
    let _ = window.emit("pluck://ui-hiding", ());
    let app = window.app_handle().clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        if let Some(w) = app.get_webview_window("main") {
            if !w.is_visible().unwrap_or(true) {
                let _ = w.destroy();
            }
        }
    });
}

fn kill_all_jobs(app: &AppHandle) {
    if let Some(state) = app.try_state::<PluckState>() {
        let jobs = state.0.lock().unwrap();
        for job in jobs.values() {
            job.cancelled
                .store(true, std::sync::atomic::Ordering::SeqCst);
            pluck::kill_tree(job.pid);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(PluckState::default())
        .setup(|app| {
            tray::create_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // X button hides to tray; downloads keep running
            WindowEvent::CloseRequested { api, .. } => {
                hide_to_tray(window);
                api.prevent_close();
            }
            // minimize also goes to tray
            WindowEvent::Resized(_) => {
                if window.is_minimized().unwrap_or(false) {
                    hide_to_tray(window);
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::fetch_metadata,
            commands::start_pluck,
            commands::cancel_pluck,
            commands::pause_pluck,
            commands::import_cookie,
            commands::delete_cookie,
            commands::list_cookies,
            commands::get_app_version,
            bookmarks::fetch_saved,
            bookmarks::list_youtube_lists,
            dump::export_dump,
            dump::import_dump,
            ledger::ledger_entries,
            ledger::ledger_record,
            ledger::find_duplicate,
            history::history_entries,
            history::history_remove,
            history::history_clear,
            commands::clear_temp,
            search_commands::list_sites,
            search_commands::search_content,
            search_commands::get_series_detail,
            search_commands::resolve_streams,
            search_commands::start_stream_pluck,
            commands::list_active_jobs,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                kill_all_jobs(app_handle);
            }
        });
}
