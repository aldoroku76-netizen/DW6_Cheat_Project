mod trainer;

use std::sync::Mutex;

use tauri::{Emitter, LogicalSize, Manager, RunEvent, Size, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use trainer::{ActionResult, TrainerHandle, TrainerSnapshot};

struct AppState {
    worker: Mutex<TrainerHandle>,
    pinned_before_overlay: Mutex<bool>,
    is_overlay: Mutex<bool>,
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Result<TrainerSnapshot, String> {
    let worker = state
        .worker
        .lock()
        .map_err(|_| "Trainer state lock poisoned".to_string())?;
    worker.get_snapshot()
}

#[tauri::command]
fn force_rescan_process(state: State<'_, AppState>) -> Result<TrainerSnapshot, String> {
    let worker = state
        .worker
        .lock()
        .map_err(|_| "Trainer state lock poisoned".to_string())?;
    worker.rescan()
}

#[tauri::command]
fn toggle_cheat(key: String, state: State<'_, AppState>) -> Result<ActionResult, String> {
    let worker = state
        .worker
        .lock()
        .map_err(|_| "Trainer state lock poisoned".to_string())?;
    worker.toggle_cheat(key)
}

#[tauri::command]
fn disable_all_cheats(state: State<'_, AppState>) -> Result<ActionResult, String> {
    let worker = state
        .worker
        .lock()
        .map_err(|_| "Trainer state lock poisoned".to_string())?;
    worker.disable_all()
}

#[tauri::command]
fn set_overlay_mode(
    compact: bool,
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let mut overlay_flag = state
        .is_overlay
        .lock()
        .map_err(|_| "Overlay lock poisoned".to_string())?;

    if compact == *overlay_flag {
        return Ok(compact);
    }

    if compact {
        let current_pin = window.is_always_on_top().unwrap_or(false);
        if let Ok(mut saved) = state.pinned_before_overlay.lock() {
            *saved = current_pin;
        }
        let _ = window.set_always_on_top(true);
        window
            .set_size(Size::Logical(LogicalSize {
                width: 72.0,
                height: 72.0,
            }))
            .map_err(|e| format!("Failed shrinking to overlay: {e}"))?;
    } else {
        let restore_pin = state
            .pinned_before_overlay
            .lock()
            .map(|g| *g)
            .unwrap_or(false);
        window
            .set_size(Size::Logical(LogicalSize {
                width: 420.0,
                height: 620.0,
            }))
            .map_err(|e| format!("Failed restoring launcher size: {e}"))?;
        let _ = window.set_always_on_top(restore_pin);
    }

    *overlay_flag = compact;
    let _ = window.emit("trainer://overlay-mode", compact);
    Ok(compact)
}

fn register_global_hotkeys(app: &tauri::App) {
    let bindings: &[(Code, &str)] = &[
        (Code::F1, "hp"),
        (Code::F2, "musou"),
        (Code::F3, "renbu"),
        (Code::F4, "level"),
        (Code::F5, "weapon"),
        (Code::F6, "horse"),
        (Code::F8, "__overlay__"),
        (Code::F9, "__disable_all__"),
    ];

    let shortcuts: Vec<Shortcut> = bindings
        .iter()
        .map(|(code, _)| Shortcut::new(None::<Modifiers>, *code))
        .collect();

    let plugin = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(move |app_handle, shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }

            let Some((_, action)) = bindings
                .iter()
                .find(|(code, _)| Shortcut::new(None::<Modifiers>, *code) == *shortcut)
            else {
                return;
            };

            let state = app_handle.state::<AppState>();
            match *action {
                "__overlay__" => {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let next = !state
                            .is_overlay
                            .lock()
                            .map(|g| *g)
                            .unwrap_or(false);
                        let _ = set_overlay_mode(next, window, state);
                    }
                }
                "__disable_all__" => {
                    if let Ok(worker) = state.worker.lock() {
                        if let Ok(res) = worker.disable_all() {
                            let _ = app_handle.emit("trainer://action", res);
                        }
                    }
                }
                cheat_key => {
                    if let Ok(worker) = state.worker.lock() {
                        if let Ok(res) = worker.toggle_cheat(cheat_key.to_string()) {
                            let _ = app_handle.emit("trainer://action", res);
                        }
                    }
                }
            }
        })
        .build();

    if app.handle().plugin(plugin).is_err() {
        return;
    }

    // Register each key independently so a conflict with one key does not block the others.
    for shortcut in shortcuts {
        let _ = app.global_shortcut().register(shortcut);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .setup(|app| {
            let worker = TrainerHandle::spawn(app.handle().clone());
            app.manage(AppState {
                worker: Mutex::new(worker),
                pinned_before_overlay: Mutex::new(false),
                is_overlay: Mutex::new(false),
            });
            register_global_hotkeys(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            force_rescan_process,
            toggle_cheat,
            disable_all_cheats,
            set_overlay_mode
        ])
        .build(tauri::generate_context!())
        .expect("error while building DW6 Trainer");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            if let Some(state) = app_handle.try_state::<AppState>() {
                if let Ok(mut worker) = state.worker.lock() {
                    worker.shutdown();
                }
            }
        }
    });
}
