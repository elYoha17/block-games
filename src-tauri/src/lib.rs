pub mod console;
pub mod game;
pub mod games;
pub mod grid;
pub mod input;
pub mod ipc;
pub mod runtime;
pub mod storage;

use std::sync::Mutex;
use tauri::Manager;

fn open_scores<'a>(
    app: &tauri::AppHandle,
    access: &'a mut storage::ScoreAccess,
    reopen: bool,
) -> Option<&'a storage::scores::ScoreStore> {
    if reopen || access.store().is_none() {
        match app.path().app_data_dir() {
            Ok(directory) if reopen => return access.reopen(&directory),
            Ok(directory) => {
                access.open(&directory);
            }
            Err(error) => {
                eprintln!("Failed to resolve application data directory: {error}");
                return None;
            }
        }
    }
    access.store()
}

#[tauri::command]
fn get_snapshot(
    state: tauri::State<'_, Mutex<ipc::IpcState>>,
) -> Result<ipc::Snapshot, ipc::ApiError> {
    state
        .lock()
        .map(|state| state.snapshot())
        .map_err(|_| ipc::ApiError::internal())
}

#[tauri::command]
fn dispatch(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<ipc::IpcState>>,
    request: ipc::Request,
) -> Result<ipc::Snapshot, ipc::ApiError> {
    let (snapshot, effect) = {
        let mut state = state.lock().map_err(|_| ipc::ApiError::internal())?;
        let retrying_score = state.has_failed_score();
        let (_, effect) = state.dispatch(request);
        if matches!(
            effect,
            console::ConsoleEffect::SaveScore { .. } | console::ConsoleEffect::RetryStorage
        ) {
            let access = app.state::<Mutex<storage::ScoreAccess>>();
            if let Ok(mut access) = access.lock() {
                let reopen = effect == console::ConsoleEffect::RetryStorage || retrying_score;
                let scores = open_scores(&app, &mut access, reopen);
                if state.storage_unavailable()
                    && let Some(scores) = scores
                {
                    state.load_records(scores);
                }
                if matches!(effect, console::ConsoleEffect::SaveScore { .. }) {
                    state.resolve_score(effect, scores);
                }
            } else if matches!(effect, console::ConsoleEffect::SaveScore { .. }) {
                state.resolve_score(effect, None);
            }
        }
        (state.snapshot(), effect)
    };
    if effect == console::ConsoleEffect::CloseApplication {
        app.exit(0);
    }
    Ok(snapshot)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let mut state = ipc::IpcState::default();
            let mut access = storage::ScoreAccess::default();
            if let Some(scores) = open_scores(app.handle(), &mut access, false) {
                state.load_records(scores);
            }
            app.manage(Mutex::new(access));
            app.manage(Mutex::new(state));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_snapshot, dispatch])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::Value;

    #[test]
    fn desktop_window_matches_product_requirements() {
        let config: Value = serde_json::from_str(include_str!("../tauri.conf.json"))
            .expect("Tauri configuration should be valid JSON");
        let windows = config["app"]["windows"]
            .as_array()
            .expect("Tauri configuration should define windows");

        assert_eq!(windows.len(), 1);
        let window = &windows[0];
        assert_eq!(window["title"], config["productName"]);
        assert_eq!(window["minWidth"], 520);
        assert_eq!(window["minHeight"], 640);
        assert_eq!(window["resizable"], true);
        assert_eq!(window["decorations"], true);
        assert_eq!(window["backgroundColor"], "#0B1015");
        assert_eq!(window["maximized"], true);
        assert_eq!(window["width"], 560);
        assert_eq!(window["height"], 680);
    }

    #[test]
    fn bundle_icons_are_available() {
        let config: Value = serde_json::from_str(include_str!("../tauri.conf.json"))
            .expect("Tauri configuration should be valid JSON");
        let icons = config["bundle"]["icon"]
            .as_array()
            .expect("Tauri configuration should define bundle icons");
        assert!(icons.iter().any(|icon| icon == "icons/icon.ico"));

        for icon in icons {
            let path = icon.as_str().expect("Icon paths should be strings");
            assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join(path).is_file());
        }
    }
}
